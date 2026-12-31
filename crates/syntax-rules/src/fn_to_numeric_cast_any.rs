use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_to_numeric_cast_any",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[cfg(test)]
#[path = "tests/fn_to_numeric_cast_any.rs"]
mod tests;
