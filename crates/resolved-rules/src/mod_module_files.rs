use std::path::{Component, Path};
use ra_ap_syntax::{TextRange, TextSize};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mod_module_files",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModulePathSource {
    Root,
    Conventional,
    Override,
}

#[must_use]
pub fn check(path: &Path, source: ModulePathSource) -> Option<Candidate> {
    (source == ModulePathSource::Conventional
        && path.file_name().is_some_and(|name| name == "mod.rs")
        && !under_test_directory(path))
    .then_some(Candidate {
        lint: &LINT,
        range: TextRange::empty(TextSize::from(0)),
        message: "mod.rs files are not allowed",
    })
}

pub(super) fn under_test_directory(path: &Path) -> bool {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name),
            Component::Prefix(_)
            | Component::RootDir
            | Component::CurDir
            | Component::ParentDir => None,
        })
        .take_while(|component| *component != "src")
        .any(|component| component == "tests")
}

#[cfg(test)]
#[path = "tests/mod_module_files.rs"]
mod tests;
