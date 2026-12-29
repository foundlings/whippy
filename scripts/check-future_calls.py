"""Compare future and wake rules with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

SHORT_NAMES = (
    "manual_async_fn",
    "async_yields_async",
    "redundant_async_block",
    "let_underscore_future",
    "manual_noop_waker",
    "waker_clone_wake",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::manual_async_fn, clippy::async_yields_async,
    clippy::redundant_async_block, clippy::let_underscore_future,
    clippy::manual_noop_waker, clippy::waker_clone_wake)]
use std::{future::Future, sync::Arc, task::{Context, Wake}};

fn manual() -> impl Future<Output = u8> { async { 1 } }

struct Receiver;
impl Receiver {
    fn captures_self(&self) -> impl Future<Output = ()> + '_ { async {} }
    fn infers_self(&self) -> impl Future<Output = ()> { async {} }
    fn excludes_self(&self) -> impl Future<Output = ()> + use<> { async {} }
}
fn excludes_input(_: &u32) -> impl Future<Output = ()> + use<> { async {} }

fn nested_future() {
    let _nested = async { std::future::ready(1) };
}

fn redundant(future: impl Future<Output = u8>) {
    let _wrapped = async move { future.await };
}

fn discarded() { let _ = std::future::ready(1); }

struct Noop;
impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
    fn wake_by_ref(self: &Arc<Self>) {}
}

struct Single;
impl Wake for Single {
    fn wake(self: Arc<Self>) {}
}

struct Legacy;
#[clippy::msrv = "1.84"]
impl Wake for Legacy {
    fn wake(self: Arc<Self>) {}
    fn wake_by_ref(self: &Arc<Self>) {}
}

fn cloned_waker(context: &Context<'_>) { context.waker().clone().wake(); }

#[allow(clippy::manual_async_fn, clippy::async_yields_async,
    clippy::redundant_async_block, clippy::let_underscore_future,
    clippy::manual_noop_waker, clippy::waker_clone_wake)]
fn suppressed() {
    let _quiet = async { async { 1 } };
    let _ = std::future::ready(2);
}

mod custom {
    #[derive(Clone)]
    pub struct Waker;
    impl Waker { pub fn wake(self) {} }
    pub trait Wake { fn wake(self); }
    pub struct Noop;
    impl Wake for Noop { fn wake(self) {} }
}

fn clean_custom() {
    let _quiet = async { 1 };
    let _ = 3;
    custom::Waker.clone().wake();
}
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
mod custom {
    #[derive(Clone)]
    pub struct Waker;
    impl Waker { pub fn wake(self) {} }
    pub trait Wake { fn wake(self); }
    pub struct Noop;
    impl Wake for Noop { fn wake(self) {} }
}
fn clean_custom() {
    let _quiet = async { 1 };
    let _ = 3;
    custom::Waker.clone().wake();
}
fn main() {}
'''
SITES = (
    ("manual_async_fn", "fn manual()", "warning"),
    ("manual_async_fn", "fn captures_self(", "warning"),
    ("manual_async_fn", "fn infers_self(", "warning"),
    ("async_yields_async", "std::future::ready(1)", "warning"),
    ("redundant_async_block", "async move { future.await }", "warning"),
    ("let_underscore_future", "let _ = std::future::ready(1);", "warning"),
    ("manual_noop_waker", "Wake for Noop", "warning"),
    ("manual_noop_waker", "Wake for Single", "warning"),
    ("waker_clone_wake", "context.waker().clone().wake();", "warning"),
)


def expected(source, level=None):
    result = Counter()
    for name, anchor, default in SITES:
        offset = source.index(anchor)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(f"clippy::{name}", "main.rs", line, column, level or default)] += 1
    return result


def configured(kind):
    return SOURCE.replace("#![warn(", f"#![{kind}(", 1)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original_driver = driver(folder, SOURCE, NAMES)
        require("positive for every requested lint", NAMES,
                {site.lint for site in locations(original_driver)})
        require("pinned default locations, levels and multiplicity",
                expected(SOURCE), locations(original_driver))

        suppressed = configured("allow")
        suppressed_driver = driver(folder, suppressed, NAMES)
        require("full suppression", Counter(), locations(suppressed_driver))
        escalated = configured("deny")
        escalated_driver = driver(folder, escalated, NAMES)
        require("deny escalation", expected(escalated, "error"), locations(escalated_driver))

        for clippy_profile in (False, True):
            report = check(root, SOURCE, NAMES, original_driver, clippy=clippy_profile)
            check(root, suppressed, NAMES, suppressed_driver, clippy=clippy_profile)
            check(root, escalated, NAMES, escalated_driver, clippy=clippy_profile)
            clean_driver = driver(folder, CLEAN, NAMES)
            require("quiet negatives", Counter(), locations(clean_driver))
            changed = check(root, CLEAN, NAMES, clean_driver, clippy=clippy_profile)
            edits(root, (SOURCE, report), (CLEAN, changed), clippy=clippy_profile)

        for site, count in sorted(locations(original_driver).items()):
            print(f"{site.lint} {site.path}:{site.line}:{site.column} {site.level} x{count}")


if __name__ == "__main__":
    main()
