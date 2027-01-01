use whippy_levels::{Level, Lint};
pub static LINT: Lint<'static> = Lint {
    name: "clippy::mutex_integer",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
