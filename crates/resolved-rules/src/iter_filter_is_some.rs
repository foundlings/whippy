use whippy_levels::Lint;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_filter_is_some",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub(crate) const MESSAGE: &str = "`filter` for `is_some` on iterator over `Option`";

#[cfg(test)]
#[path = "tests/iter_filter_is_some.rs"]
mod tests;
