"""Compare written async trait implementations with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package
from nagz_differential import Finding, require

LINT = "clippy::unused_async_trait_impl"
SOURCE = """#![warn(clippy::unused_async_trait_impl)]
#![allow(dead_code)]
use std::future::Future;

trait Contract {
    async fn value(&self) -> u32;
    async fn pending(&self) -> u32;
    async fn nested(&self) -> u32;
    async fn unfinished(&self) -> u32;
}

struct Service;

impl Contract for Service {
    async fn value(&self) -> u32 { 4 } // warn
    async fn pending(&self) -> u32 { std::future::ready(5).await }
    async fn nested(&self) -> u32 { // warn
        let _future = async { std::future::ready(()).await };
        6
    }
    async fn unfinished(&self) -> u32 { todo!() }
}

impl Service {
    async fn inherent(&self) -> u32 { 7 }
}

trait GenericContract { async fn number() -> u32; }
struct Wrapper<T>(std::marker::PhantomData<T>);
impl<T: Sized> GenericContract for Wrapper<T> {
    async fn number() -> u32 { 8 } // warn
}

fn main() {}
"""


def expected(source, reference):
    messages = driver(reference, source, {LINT})
    marked = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if line.rstrip().endswith("// warn"):
            marked[(line_number, line.index("async fn") + 1)] += 1
    actual = Counter((site.line, site.column) for site, count in locations(messages).items()
                     for _ in range(count))
    require("pinned async trait implementation locations", marked, actual)
    return messages


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original_expected = expected(SOURCE, reference)
        initial_native = check(root, SOURCE, {LINT}, original_expected, messages=True)
        initial_clippy = check(root, SOURCE, {LINT}, original_expected,
                               messages=True, clippy=True)
        changed_source = SOURCE.replace("async fn value(&self) -> u32 { 4 }",
                                        "fn value(&self) -> impl Future<Output = u32> { std::future::ready(4) }", 1)
        changed_expected = expected(changed_source, reference)
        changed_native = check(root, changed_source, {LINT}, changed_expected, messages=True)
        changed_clippy = check(root, changed_source, {LINT}, changed_expected,
                               messages=True, clippy=True)
        edits(root, (SOURCE, initial_native), (changed_source, changed_native))
        edits(root, (SOURCE, initial_clippy), (changed_source, changed_clippy), clippy=True)

        default_source = SOURCE.replace("#![warn(clippy::unused_async_trait_impl)]\n", "", 1)
        default_expected = driver(reference, default_source, {LINT})
        report = check(root, default_source, {LINT}, default_expected, messages=True)
        check(root, default_source, {LINT}, default_expected, messages=True, clippy=True)
        if any(d["code"] == LINT for d in report["diagnostics"]):
            raise ValueError("default allow emitted unused_async_trait_impl")

        denied_source = SOURCE.replace("#![warn(clippy::unused_async_trait_impl)]",
                                       "#![deny(clippy::unused_async_trait_impl)]", 1)
        denied_expected = driver(reference, denied_source, {LINT})
        check(root, denied_source, {LINT}, denied_expected, messages=True)
        check(root, denied_source, {LINT}, denied_expected, messages=True, clippy=True)

        policy_source = """#![allow(dead_code)]
trait Contract { async fn value(&self) -> u32; }
struct Service;
impl Contract for Service {
    #[allow(clippy::unused_async_trait_impl)]
    async fn value(&self) -> u32 { 4 }
}
impl Contract for () {
    #[deny(clippy::unused_async_trait_impl)]
    async fn value(&self) -> u32 { 5 }
}
fn main() {}
"""
        policy_expected = driver(reference, policy_source, {LINT})
        require("local suppression and deny levels",
                Counter({Finding(LINT, "main.rs", 10, 5, "error"): 1}),
                locations(policy_expected))
        check(root, policy_source, {LINT}, policy_expected, messages=True)
        check(root, policy_source, {LINT}, policy_expected, messages=True, clippy=True)
    print("Pinned async trait implementation locations and served reversal matched.")


if __name__ == "__main__":
    main()
