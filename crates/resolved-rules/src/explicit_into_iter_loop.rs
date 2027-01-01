use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_into_iter_loop",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[cfg(test)]
#[path = "tests/explicit_into_iter_loop.rs"]
mod tests;
