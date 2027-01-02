pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::std_instead_of_core",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const MESSAGE: &str = "used import from `std` instead of `core`";

/// Returns the canonical core path for one supported direct standard-library reexport.
pub(crate) fn canonical(module: &str, item: &str) -> Option<&'static str> {
    match (module, item) {
        ("cmp", "Ordering") => Some("cmp::Ordering"),
        ("option", "Option") => Some("option::Option"),
        ("result", "Result") => Some("result::Result"),
        ("time", "Duration") => Some("time::Duration"),
        ("marker", "PhantomData") => Some("marker::PhantomData"),
        ("num", "NonZeroU8") => Some("num::nonzero::NonZeroU8"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/std_instead_of_core.rs"]
mod tests;
