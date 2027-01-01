use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::shadow_reuse",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
