use whippy_levels::Lint;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_filter_is_ok",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub(crate) const MESSAGE: &str = "`filter` for `is_ok` on iterator over `Result`s";

#[cfg(test)]
#[path = "tests/iter_filter_is_ok.rs"]
mod tests;
