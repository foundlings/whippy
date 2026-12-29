mod lint_groups_priority;
use std::path::Path;
use whippy_discovery::resolution::Member;
use whippy_levels::{Levels, PriorityConflict};
use crate::diagnostic::Diagnostic;

pub(crate) fn append(
    root: &Path,
    path: &Path,
    source: &str,
    member: &Member,
    levels: &Levels,
    conflicts: &[PriorityConflict],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for conflict in conflicts {
        if let Some(diagnostic) = lint_groups_priority::diagnostic(
            root,
            path,
            source,
            &member.package.name,
            member
                .package
                .targets
                .first()
                .map_or("manifest", |target| target.name.as_str()),
            levels,
            conflict,
        ) {
            diagnostics.push(diagnostic);
        }
    }
}
