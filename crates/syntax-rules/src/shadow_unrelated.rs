use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::shadow_unrelated",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
