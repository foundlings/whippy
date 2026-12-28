#!/usr/bin/env python3
"""Compare direct item contract controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {f"clippy::{name}" for name in (
    "default_constructed_unit_structs", "derivable_impls", "serde_api_misuse",
    "builtin_type_shadow", "unsafe_removed_from_name",
)}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::default_constructed_unit_structs, clippy::derivable_impls,
    clippy::serde_api_misuse, clippy::builtin_type_shadow,
    clippy::unsafe_removed_from_name)]
struct Empty;
#[derive(Default)] struct DerivedEmpty;
impl DerivedEmpty { fn make() -> Self { Self::default() } }
struct Settings { enabled: bool, count: u8 }
impl Default for Settings {
    fn default() -> Self { Self { enabled: false, count: 0 } }
}
mod serde {
    pub mod de {
        pub trait Visitor<'de> {
            fn visit_str(&self, value: &str) -> Result<(), ()>;
            fn visit_string(&self, value: String) -> Result<(), ()>;
        }
    }
}
struct LocalVisitor;
impl<'de> serde::de::Visitor<'de> for LocalVisitor {
    fn visit_string(&self, _: String) -> Result<(), ()> { Ok(()) }
}
fn builtin_shadow<f32>(value: f32) { let _ = value; }
mod api { pub fn unsafe_read() {} }
use api::unsafe_read as read;
mod user { pub trait Default { fn make() {} } }
struct Local;
impl user::Default for Local { fn make() {} }
struct NonEmpty(u8);
impl Default for NonEmpty { fn default() -> Self { Self(1) } }
fn quiet() { let _ = NonEmpty::default(); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
struct Empty;
#[derive(Default)] struct DerivedEmpty;
impl DerivedEmpty { fn make() -> Self { Self } }
struct Settings { enabled: bool, count: u8 }
impl Default for Settings {
    fn default() -> Self { Self { enabled: true, count: 1 } }
}
mod serde {
    pub mod de { pub trait Visitor<'de> { fn visit_str(&self, _: &str) -> Result<(), ()>; } }
}
struct TextVisitor;
impl<'de> serde::de::Visitor<'de> for TextVisitor {
    fn visit_str(&self, _: &str) -> Result<(), ()> { Ok(()) }
}
mod api { pub fn safe_read() {} }
use api::safe_read as read;
fn main() {}
'''

def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        original_driver = driver(root, SOURCE, NAMES)
        clean_driver = driver(root, CLEAN, NAMES)
        observed = {site.lint for site in locations(original_driver)}
        require("all supported exact-name positives", {
            "clippy::default_constructed_unit_structs", "clippy::derivable_impls",
            "clippy::builtin_type_shadow", "clippy::unsafe_removed_from_name",
        }, observed)
        if "clippy::serde_api_misuse" in observed:
            raise ValueError("a local same-named Visitor trait must not satisfy serde identity")
        allow_source = SOURCE.replace("#![warn(", "#![allow(", 1)
        deny_source = SOURCE.replace("#![warn(", "#![deny(", 1)
        allow_driver = driver(root, allow_source, NAMES)
        deny_driver = driver(root, deny_source, NAMES)
        require("allow suppression", Counter(), locations(allow_driver))
        denied = locations(deny_driver)
        if not denied or any(site.level != "error" for site in denied):
            raise ValueError(("deny escalation", denied))
        check(root, allow_source, NAMES, allow_driver)
        check(root, deny_source, NAMES, deny_driver)
        require("quiet negatives", Counter(), locations(clean_driver))
        for profile in (False, True):
            original = check(root, SOURCE, NAMES, original_driver, clippy=profile)
            changed = check(root, CLEAN, NAMES, clean_driver, clippy=profile)
            edits(root, (SOURCE, original), (CLEAN, changed), clippy=profile)
        print("pinned item contract positives, quiet negatives, both profiles and served reversal")

if __name__ == "__main__":
    main()
