//! Translate checked snapshot IDs before exposing workspace diagnostics.
use super::{
    CacheKey, Native,
    output::{render, Text},
    workspace::Error,
};
use crate::diagnostic::{Code, Diagnostic, LocationKind, NativeLocation, Position, SourceRange};
use std::{path::Path, rc::Rc};
use whippy_lint_api::Fix;
use whippy_lint_host::{
    inventory::Entry,
    targets::{Location, TargetFinding},
};

impl Native {
    pub(super) fn target_diagnostics(
        &mut self,
        index: usize,
        key: CacheKey,
        code: Code,
        entries: &[Entry],
        encode: impl FnOnce() -> Result<String, serde_json::Error>,
    ) -> Result<Vec<Diagnostic>, Error> {
        if let Some(rows) = self.target_cache.get(&key) {
            return translate(code, entries, rows);
        }
        let (rule, _) = self.rules.get(index).ok_or(Error::Partial)?;
        let files: Vec<_> = entries.iter().map(|entry| entry.source.as_str()).collect();
        let facts = encode()?;
        self.callbacks = self.callbacks.saturating_add(1);
        let mut rows = rule.scan_targets(&files, &facts)?;
        rows.sort_by_key(|row| match row.location {
            Location::Whole { file, .. } => (false, file, false, 0, 0),
            Location::Span {
                file, start, end, ..
            } => (false, file, true, start, end),
            Location::Virtual => (true, 0, false, 0, 0),
        });
        let diagnostics = translate(code, entries, &rows)?;
        let size = rows
            .iter()
            .fold(std::mem::size_of_val(rows.as_slice()), |sum, row| {
                sum.saturating_add(row.message.capacity())
                    .saturating_add(
                        row.related
                            .capacity()
                            .saturating_mul(std::mem::size_of::<Location>()),
                    )
                    .saturating_add(row.edit.as_ref().map_or(0, |(_, text)| text.capacity()))
            });
        if self.reserve_cache(size) {
            self.target_cache.insert(key, Rc::from(rows));
        }
        Ok(diagnostics)
    }
}

fn entry(entries: &[Entry], file: u32) -> Result<&Entry, Error> {
    entries
        .get(usize::try_from(file).map_err(|_| Error::Invalid)?)
        .ok_or(Error::Invalid)
}

fn related(entries: &[Entry], location: Location) -> Result<SourceRange, Error> {
    let Location::Span {
        file, start, end, ..
    } = location
    else {
        return Err(Error::Invalid);
    };
    let file = entry(entries, file)?;
    let position = |offset| {
        Ok::<_, Error>(Position::at(
            &file.source,
            usize::try_from(offset).map_err(|_| Error::Invalid)?,
        ))
    };
    let end = position(end)?;
    Ok(SourceRange {
        path: file.path.clone().into(),
        start: position(start)?,
        end_line: end.line,
        end_column: end.column,
    })
}

fn translate(
    code: Code,
    entries: &[Entry],
    rows: &[TargetFinding],
) -> Result<Vec<Diagnostic>, Error> {
    rows.iter()
        .map(|row| {
            let (kind, file, start, end) = match row.location {
                Location::Span {
                    file, start, end, ..
                } => (LocationKind::Span, Some(entry(entries, file)?), start, end),
                Location::Whole { file, .. } => {
                    (LocationKind::Whole, Some(entry(entries, file)?), 0, 0)
                },
                Location::Virtual => (LocationKind::Virtual, None, 0, 0),
            };
            let mut result = if let Some(file) = file {
                let (fix, replacement) = row
                    .edit
                    .as_ref()
                    .map_or((Fix::None, ""), |(fix, text)| (*fix, text.as_str()));
                let finding = Text {
                    start,
                    end,
                    message: &row.message,
                    fix,
                    replacement,
                };
                let mut result = render(
                    code,
                    Path::new(&file.path),
                    &file.source,
                    finding,
                    "",
                    "",
                    "workspace",
                );
                if matches!(kind, LocationKind::Whole) {
                    result.primary_spans.clear();
                    result.site.as_mut().ok_or(Error::Invalid)?.position = None;
                }
                result
            } else {
                Diagnostic {
                    code,
                    message: row.message.clone(),
                    site: None,
                    suggestions: vec![],
                    primary_spans: vec![],
                    native_location: None,
                }
            };
            result.native_location = Some(Box::new(NativeLocation {
                location_kind: kind,
                related_spans: row
                    .related
                    .iter()
                    .map(|&loc| related(entries, loc))
                    .collect::<Result<_, _>>()?,
            }));
            Ok(result)
        })
        .collect()
}
