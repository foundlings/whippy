"""Compare written async trait implementations with pinned Clippy."""
from collections import Counter
from pathlib import Path
import argparse
import os
import subprocess
import tempfile

from rule_controls import BINARY, check, driver, edits, locations, package
from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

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


def main(nagz=None):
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
        if nagz is not None:
            check_binary(nagz)
            nagz_source = """#![allow(dead_code)]
trait Contract { async fn value(&self); async fn awaited(&self); }
struct Service;
impl Contract for Service {
    async fn value(&self) {}
    async fn awaited(&self) { std::future::ready(()).await; }
}
fn main() {}
"""
            (root / "main.rs").write_text(nagz_source)
            env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
            reference_run = subprocess.run(
                [nagz, "--threads", "1", f"-W{LINT}"], cwd=root,
                env=env, capture_output=True, text=True, timeout=60)
            pinned = parse_nagz(reference_run.returncode, reference_run.stdout,
                                reference_run.stderr)
            wanted = Counter({Finding(LINT, "main.rs", 5, 5, "warning"): 1})
            require("pinned nagz async trait implementation control", wanted, pinned)
            scanned = subprocess.run(
                [BINARY, root, "--compat=nagz", f"-W{LINT}", "--message-format=json"],
                env=env, capture_output=True, timeout=180)
            observed = parse_whippy(scanned.returncode, scanned.stdout, profile=True)
            require("Whippy nagz async trait implementation control", pinned,
                    Counter({site: count for site, count in observed.items() if site.lint == LINT}))
    print("Pinned async trait implementation locations and served reversal matched.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nagz", type=Path, default=os.environ.get("WHIPPY_NAGZ") or None)
    arguments = parser.parse_args()
    main(arguments.nagz.resolve() if arguments.nagz else None)
