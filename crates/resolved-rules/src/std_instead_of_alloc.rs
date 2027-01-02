use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::std_instead_of_alloc",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub const MESSAGE: &str = "type is imported from std when available in alloc";

pub(crate) fn canonical(module: &str, item: &str) -> Option<&'static str> {
    match (module, item) {
        ("string", "String") => Some("string::String"),
        ("vec", "Vec") => Some("vec::Vec"),
        ("boxed", "Box") => Some("boxed::Box"),
        ("rc", "Rc") => Some("rc::Rc"),
        ("sync", "Arc") => Some("sync::Arc"),
        ("borrow", "Cow") => Some("borrow::Cow"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/std_instead_of_alloc.rs"]
mod tests;
