"""Compare standard value checks with original pinned compiler controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

SHORT_NAMES = (
    "drop_non_drop",
    "forget_non_drop",
    "const_is_empty",
    "manual_hash_one",
    "missing_const_for_thread_local",
    "duration_subsec",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::drop_non_drop, clippy::forget_non_drop, clippy::const_is_empty,
    clippy::manual_hash_one, clippy::missing_const_for_thread_local, clippy::duration_subsec)]
use std::hash::{BuildHasher, Hash, Hasher};
use std::time::Duration;
struct NoDrop;
fn positive(b: impl BuildHasher, duration: Duration) {
    std::mem::drop(NoDrop);
    std::mem::forget(NoDrop);
    let empty: &str = "";
    let _ = empty.is_empty();
    let mut hasher = b.build_hasher();
    5u8.hash(&mut hasher);
    let _ = hasher.finish();
    let _ = duration.subsec_nanos() / 1_000;
}
thread_local! { static LOCAL: u32 = 1; }
mod custom {
    pub struct Value;
    pub fn drop(_: Value) {}
    pub fn forget(_: Value) {}
    pub fn is_empty(_: &Value) -> bool { false }
    pub fn build_hasher() {}
    pub fn finish() {}
    pub fn subsec_nanos() -> u32 { 1 }
}
fn quiet() {
    let value = custom::Value;
    custom::drop(value);
    custom::forget(value);
    let _ = custom::is_empty(&custom::Value);
    let _ = custom::build_hasher();
    let _ = custom::finish();
    let _ = custom::subsec_nanos() / 1_000;
}
fn runtime_empty(value: &str, duration: Duration) {
    let _ = value.is_empty();
    let _ = duration.subsec_nanos() / 999;
}
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::time::Duration;
struct NoDrop;
fn quiet(value: &str, duration: Duration) {
    let _ = value.is_empty();
    let _ = duration.subsec_nanos() / 999;
    let _ = NoDrop;
}
mod custom {
    pub struct Value;
    pub fn drop(_: Value) {}
    pub fn forget(_: Value) {}
    pub fn is_empty(_: &Value) -> bool { false }
    pub fn subsec_nanos() -> u32 { 1 }
}
fn custom_calls() {
    custom::drop(custom::Value);
    custom::forget(custom::Value);
    let _ = custom::is_empty(&custom::Value);
    let _ = custom::subsec_nanos() / 1_000;
}
fn main() {}
'''
LEVEL_ATTRIBUTE = "#![warn(" + ", ".join(NAMES) + ")]"
SUPPRESSED = SOURCE.replace(LEVEL_ATTRIBUTE, "#![allow(" + ", ".join(NAMES) + ")]", 1)
ESCALATED = SOURCE.replace(LEVEL_ATTRIBUTE, "#![deny(" + ", ".join(NAMES) + ")]", 1)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        for clippy in (False, True):
            original_driver = driver(root, SOURCE, NAMES)
            observed = {site.lint for site in locations(original_driver)}
            require("pinned driver has every named positive", NAMES, observed)
            suppressed_driver = driver(root, SUPPRESSED, NAMES)
            require("allow suppresses all named checks", Counter(), locations(suppressed_driver))
            escalated_driver = driver(root, ESCALATED, NAMES)
            require("deny escalates each named check", NAMES,
                    {site.lint for site in locations(escalated_driver)
                     if site.level == "error"})
            original = check(root, SOURCE, NAMES, original_driver, clippy=clippy)
            check(root, SUPPRESSED, NAMES, suppressed_driver, clippy=clippy)
            check(root, ESCALATED, NAMES, escalated_driver, clippy=clippy)
            clean_driver = driver(root, CLEAN, NAMES)
            require("clean negatives stay quiet in pinned driver", Counter(),
                    locations(clean_driver))
            clean = check(root, CLEAN, NAMES, clean_driver, clippy=clippy)
            edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
            print(f"matched six named controls in {'clippy' if clippy else 'default'} profile")


if __name__ == "__main__":
    main()
