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
#[must_use]
struct Marked;
#[must_use]
fn marked_call() -> NoDrop { NoDrop }
fn quiet_drops() {
    std::mem::drop(Marked);
    std::mem::drop(marked_call());
    std::mem::drop(async {});
    let deferred = async {};
    std::mem::drop(deferred);
}
fn positive(b: impl BuildHasher, duration: Duration) {
    std::mem::drop(NoDrop);
    std::mem::forget(NoDrop);
    let _ = "".is_empty();
    let _ = b"".is_empty();
    let mut hasher = b.build_hasher();
    5u8.hash(&mut hasher);
    let _ = hasher.finish();
    let _ = duration.subsec_nanos() / 1_000;
    let _ = duration.subsec_nanos() / (10 * 100);
    const NANOS_PER_MICRO: u32 = 1_000;
    let _ = duration.subsec_nanos() / NANOS_PER_MICRO;
}
fn single_finish(builder: impl BuildHasher, value: u8) -> u64 {
    let mut state = builder.build_hasher();
    value.hash(&mut state);
    state.finish()
}
fn finish_twice(builder: impl BuildHasher, value: u8) -> u64 {
    let mut state = builder.build_hasher();
    value.hash(&mut state);
    let _ = state.finish();
    state.finish()
}
thread_local! { static LOCAL: u32 = 1; }
fn runtime_value() -> u32 { 1 }
thread_local! {
    static CONST_CALL: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
    static TRAIT_CALL: std::cell::RefCell<String> = std::cell::RefCell::default();
    static RUNTIME_CALL: u32 = runtime_value();
}
#[clippy::msrv = "1.58"]
fn legacy_thread_local() {
    thread_local! { static LEGACY: u32 = 2; }
}
#[clippy::msrv = "1.59"]
fn supported_thread_local() {
    thread_local! { static SUPPORTED: u32 = 3; }
}
mod custom {
    pub struct Value;
    pub fn drop(_: Value) {}
    pub fn forget(_: Value) {}
    pub fn is_empty(_: &Value) -> bool { false }
    impl Value {
        pub fn is_empty(&self) -> bool { false }
        pub fn hash(&self, _: &mut Hasher) {}
    }
    pub struct Builder;
    pub struct Hasher;
    impl Builder { pub fn build_hasher(&self) -> Hasher { Hasher } }
    impl Hasher { pub fn finish(&self) -> u64 { 0 } }
    pub struct Clock;
    impl Clock { pub fn subsec_nanos(&self) -> u32 { 1 } }
}
fn quiet() {
    custom::drop(custom::Value);
    custom::forget(custom::Value);
    let _ = custom::is_empty(&custom::Value);
    let value = custom::Value;
    let _ = value.is_empty();
    let builder = custom::Builder;
    let mut hasher = builder.build_hasher();
    value.hash(&mut hasher);
    let _ = hasher.finish();
    let _ = custom::Clock.subsec_nanos() / 1_000;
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
LEVEL_ATTRIBUTE = (
    "#![warn(clippy::drop_non_drop, clippy::forget_non_drop, clippy::const_is_empty,\n"
    "    clippy::manual_hash_one, clippy::missing_const_for_thread_local, clippy::duration_subsec)]"
)
ORDERED_NAMES = ", ".join(f"clippy::{name}" for name in SHORT_NAMES)
SUPPRESSED = SOURCE.replace(LEVEL_ATTRIBUTE, f"#![allow({ORDERED_NAMES})]", 1)
ESCALATED = SOURCE.replace(LEVEL_ATTRIBUTE, f"#![deny({ORDERED_NAMES})]", 1)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        for clippy in (False, True):
            original_driver = driver(root.parent, SOURCE, NAMES)
            observed = {site.lint for site in locations(original_driver)}
            require("pinned driver has every named positive", NAMES, observed)
            suppressed_driver = driver(root.parent, SUPPRESSED, NAMES)
            require("allow suppresses all named checks", Counter(), locations(suppressed_driver))
            escalated_driver = driver(root.parent, ESCALATED, NAMES)
            require("deny escalates each named check", NAMES,
                    {site.lint for site in locations(escalated_driver)
                     if site.level == "error"})
            original = check(root, SOURCE, NAMES, original_driver, clippy=clippy)
            check(root, SUPPRESSED, NAMES, suppressed_driver, clippy=clippy)
            check(root, ESCALATED, NAMES, escalated_driver, clippy=clippy)
            clean_driver = driver(root.parent, CLEAN, NAMES)
            require("clean negatives stay quiet in pinned driver", Counter(),
                    locations(clean_driver))
            clean = check(root, CLEAN, NAMES, clean_driver, clippy=clippy)
            edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
            print(f"matched six named controls in {'clippy' if clippy else 'default'} profile")


if __name__ == "__main__":
    main()
