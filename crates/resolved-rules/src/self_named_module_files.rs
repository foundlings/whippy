use std::path::Path;
use crate::mod_module_files::ModulePathSource;
use ra_ap_syntax::{TextRange, TextSize};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::self_named_module_files",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn check(path: &Path, source: ModulePathSource, has_children: bool) -> Option<Candidate> {
    (source == ModulePathSource::Conventional
        && has_children
        && path.file_name().is_some_and(|name| name != "mod.rs")
        && path.extension().is_some_and(|extension| extension == "rs"))
    .then_some(Candidate {
        lint: &LINT,
        range: TextRange::empty(TextSize::from(0)),
        message: "mod.rs files are required for modules with children",
    })
}

#[cfg(test)]
#[path = "tests/self_named_module_files.rs"]
mod tests;
