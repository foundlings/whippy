use std::path::Path;
use whippy_lint_api::{Finding, Fix};
use crate::diagnostic::{
    Applicability, Code, Diagnostic, Edit, Position, Site, SourceRange, Suggestion,
};

pub(super) fn diagnostic(
    code: Code,
    path: &Path,
    source: &str,
    row: &Finding,
    package: &str,
    target: &str,
    mode: &'static str,
) -> Diagnostic {
    render(
        code,
        path,
        source,
        Text {
            start: row.start,
            end: row.end,
            message: &row.message,
            fix: row.fix,
            replacement: &row.replacement,
        },
        package,
        target,
        mode,
    )
}

pub(super) struct Text<'a> {
    pub start: u32,
    pub end: u32,
    pub message: &'a str,
    pub fix: Fix,
    pub replacement: &'a str,
}

pub(super) fn render(
    code: Code,
    path: &Path,
    source: &str,
    row: Text<'_>,
    package: &str,
    target: &str,
    mode: &'static str,
) -> Diagnostic {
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
        message: row.message.to_owned(),
        site: Some(Site {
            path: path.to_owned(),
            package: package.to_owned(),
            target: target.to_owned(),
            module: String::new(),
            mode,
            position: Some(start()),
        }),
        native_location: None,
        primary_spans: vec![range()],
        suggestions: applicability
            .into_iter()
            .map(|applicability| Suggestion {
                applicability,
                edits: vec![Edit {
                    source: range(),
                    replacement: row.replacement.to_owned(),
                }],
            })
            .collect(),
    }
}
