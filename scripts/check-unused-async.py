"""Compare written async functions with the pinned Clippy control."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unused_async"
SOURCE = """#![warn(clippy::unused_async)]
#![allow(dead_code)]

async fn plain() {} // warn
async fn awaited() { async {}.await; }
async fn nested_block_await() { { async {}.await; } }
async fn nested_async_await() { async { async {}.await; }; } // warn
async fn referenced() {}
async fn reference_use() { let callback = referenced; drop(callback); }
async fn used() {}
fn call_used() { used(); }
trait Contract { async fn trait_method(); }
impl Contract for () { async fn trait_method() {} }
async fn unfinished() { todo!() }
fn main() {}
"""


def expected(source, reference):
    messages = driver(reference, source, {LINT})
    marked = Counter((line_number, line.index("async fn") + 1)
                     for line_number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// warn"))
    actual = Counter((site.line, site.column) for site, count in locations(messages).items()
                     for _ in range(count))
    require("pinned async function locations", marked, actual)
    return messages


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original_expected = expected(SOURCE, reference)
        initial = check(root, SOURCE, {LINT}, original_expected, messages=True, clippy=True)
        changed_source = SOURCE.replace("async fn plain() {} // warn", "fn plain() {}", 1)
        changed_expected = expected(changed_source, reference)
        changed = check(root, changed_source, {LINT}, changed_expected,
                        messages=True, clippy=True)
        edits(root, (SOURCE, initial), (changed_source, changed), clippy=True)

        default_source = SOURCE.replace("#![warn(clippy::unused_async)]",
                                        "#![allow(clippy::unused_async)]", 1)
        default_expected = driver(reference, default_source, {LINT})
        report = check(root, default_source, {LINT}, default_expected, messages=True)
        if any(d["code"] == LINT for d in report["diagnostics"]):
            raise ValueError("default allow emitted unused_async")

        denied_source = SOURCE.replace("#![warn(clippy::unused_async)]",
                                       "#![deny(clippy::unused_async)]", 1)
        denied_expected = driver(reference, denied_source, {LINT})
        check(root, denied_source, {LINT}, denied_expected, messages=True, clippy=True)
    print("Pinned written async function locations and served reversal matched.")


if __name__ == "__main__":
    main()
