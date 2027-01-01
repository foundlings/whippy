use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::shadow_same",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
