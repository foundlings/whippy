"""Compare redundant async block cases with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

NAME = "clippy::redundant_async_block"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::redundant_async_block)]
use std::future::{Future, IntoFuture};

async fn nested() -> u8 { 1 }

fn local(future: impl Future<Output = u8>) {
    let _ = async { future.await };
    let inner = async { 2 };
    let _ = async { inner.await };
    let _ = async { async { 3 }.await };
}

fn parameter(future: impl Future<Output = u8>) -> impl Future<Output = u8> {
    async { future.await }
}

fn move_local() {
    let future = async { 4 };
    let _ = async move { future.await };
}

fn move_parameter(future: impl Future<Output = u8>) -> impl Future<Output = u8> {
    async move { future.await }
}

fn multiple(future: impl Future<Output = u8>) {
    let _ = async { future.await; 1 };
}

fn calls(future: impl Future<Output = u8>) {
    let _ = async { make_future(future).await };
}

fn into_future(future: impl IntoFuture<Output = u8>) {
    let _ = async { future.await };
}

fn borrowed(s: String) {
    let _ = async { async { s.len() }.await };
}

fn await_in_async<FN, F>(f: FN) -> impl Future<Output = u8>
where
    FN: FnOnce() -> F,
    F: Future<Output = u8>,
{
    async { async { f().await + 1 }.await }
}

fn mixed_capture(s: String, f: impl Future<Output = usize>) {
    let _ = async { async { f.await + s.len() }.await };
}
fn make_future<F: Future>(future: F) -> F { future }

#[allow(clippy::redundant_async_block)]
fn locally_allowed(future: impl Future<Output = u8>) {
    let _ = async { future.await };
}

fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::future::{Future, IntoFuture};
fn nested() {}
fn local(future: impl Future<Output = u8>) {
    let _ = future;
    let inner = async { 2 };
    let _ = inner;
}
fn parameter(future: impl Future<Output = u8>) -> impl Future<Output = u8> { future }
fn move_local() { let future = async { 4 }; let _ = future; }
fn move_parameter(future: impl Future<Output = u8>) -> impl Future<Output = u8> { future }
fn multiple(future: impl Future<Output = u8>) { let _ = future; }
fn calls(future: impl Future<Output = u8>) { let _ = future; }
fn into_future(future: impl IntoFuture<Output = u8>) { let _ = future; }
fn borrowed(s: String) { let _ = s; }
fn await_in_async<FN, F>(f: FN) -> impl Future<Output = u8>
where FN: FnOnce() -> F, F: Future<Output = u8>, { async { 1 } }
fn make_future<F: Future>(future: F) -> F { future }
fn locally_allowed(future: impl Future<Output = u8>) { let _ = future; }
fn main() {}
'''


def expected(source, level="warning"):
    result = Counter()
    for anchor in (
        "async { future.await }",
        "async { inner.await }",
        "async { async { 3 }.await }",
        "async { async { f().await + 1 }.await }",
        "async move { future.await }",
    ):
        offset = source.index(anchor)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(NAME, "main.rs", line, column, level)] += 1
    offset = source.index("async { future.await }", source.index("fn parameter"))
    line = source.count("\n", 0, offset) + 1
    column = offset - source.rfind("\n", 0, offset)
    result[Finding(NAME, "main.rs", line, column, level)] += 1
    offset = source.index("async move { future.await }", source.index("fn move_parameter"))
    line = source.count("\n", 0, offset) + 1
    column = offset - source.rfind("\n", 0, offset)
    result[Finding(NAME, "main.rs", line, column, level)] += 1
    return result


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        pinned = driver(folder, SOURCE, NAMES)
        require("pinned diagnostic starts, levels and multiplicity", expected(SOURCE), locations(pinned))
        suppressed_source = SOURCE.replace("#![warn(", "#![allow(", 1)
        suppressed = driver(folder, suppressed_source, NAMES)
        require("crate-level allow", Counter(), locations(suppressed))
        require("locally allowed site is absent", 0, sum(
            count for site, count in locations(pinned).items()
            if site.line == SOURCE.count("\n", 0, SOURCE.index("async { future.await }", SOURCE.index("fn locally_allowed"))) + 1
        ))
        clean_driver = driver(folder, CLEAN, NAMES)
        require("quiet negative cases", Counter(), locations(clean_driver))
        for clippy_profile in (False, True):
            report = check(root, SOURCE, NAMES, pinned, clippy=clippy_profile)
            check(root, suppressed_source, NAMES, suppressed, clippy=clippy_profile)
            clean_report = check(root, CLEAN, NAMES, clean_driver, clippy=clippy_profile)
            edits(root, (SOURCE, report), (CLEAN, clean_report), clippy=clippy_profile)
        print("redundant async block starts, exclusions, allow and served reversal matched in both profiles")


if __name__ == "__main__":
    main()
