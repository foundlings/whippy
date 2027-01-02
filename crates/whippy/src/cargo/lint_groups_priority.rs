use std::path::Path;
use whippy_levels::{Level, Lint, PriorityConflict};
use crate::diagnostic::{Code, Diagnostic, Position, Severity, Site};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::lint_groups_priority",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub(super) fn diagnostic(
    root: &Path,
    manifest: &Path,
    source: &str,
    package: &str,
    target: &str,
    levels: &whippy_levels::Levels,
    conflict: &PriorityConflict,
) -> Option<Diagnostic> {
    let severity = match levels.level(&LINT) {
        Level::Allow => return None,
        Level::Warn => Severity::Warning,
        Level::Deny | Level::Forbid => Severity::Error,
    };
    let relative = manifest.strip_prefix(root).unwrap_or(manifest).to_owned();
    let position = position(source, conflict.group_range.start)?;
    Some(Diagnostic {
        suggestions: Vec::new(),
        native_location: None,
        primary_spans: Vec::new(),
        code: Code::Lint(&LINT, severity),
        message: format!(
            "lint group `{}` has the same priority as lint `{}`; Cargo ignores table order",
            conflict.group, conflict.lint,
        ),
        site: Some(Site {
            path: relative,
            package: package.to_owned(),
            target: target.to_owned(),
            mode: "normal",
            module: String::new(),
            position: Some(position),
        }),
    })
}

fn position(source: &str, offset: usize) -> Option<Position> {
    let prefix = source.get(..offset)?;
    let mut position = Position { line: 1, column: 1 };
    for character in prefix.chars() {
        if character == '\n' {
            position.line = position.line.saturating_add(1);
            position.column = 1;
        } else {
            position.column = position.column.saturating_add(1);
        }
    }
    Some(position)
}

#[cfg(test)]
#[path = "lint_groups_priority/tests/lint_groups_priority.rs"]
mod tests;
