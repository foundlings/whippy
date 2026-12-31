"""Compare written async functions with the pinned Clippy control."""
from collections import Counter
from pathlib import Path
import tempfile
import subprocess
import os
import argparse

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require
from rule_controls import BINARY, check, driver, edits, locations, package

LINT = "clippy::unused_async"
SOURCE = """#![warn(clippy::unused_async)]
#![allow(dead_code)]

async fn plain() {} // warn
async fn awaited() { std::future::ready(()).await; }
async fn nested_block_await() { { std::future::ready(()).await; } }
async fn nested_async_await() { let _future = async { std::future::ready(()).await; }; } // warn
async fn referenced() {}
async fn reference_use() { let _callback = referenced; } // warn
async fn used() {} // warn
fn call_used() { let _future = used(); }
struct Unit;
impl Unit { async fn method(&self) {} } // warn
trait Contract { async fn trait_method(); }
impl Contract for () { async fn trait_method() {} }
async fn unfinished() { todo!() }
async fn unimplemented_task() { unimplemented!() }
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


def main(nagz=None):
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        original_expected = expected(SOURCE, reference)
        initial_native = check(root, SOURCE, {LINT}, original_expected, messages=True)
        initial_clippy = check(root, SOURCE, {LINT}, original_expected,
                               messages=True, clippy=True)
        changed_source = SOURCE.replace("async fn plain() {} // warn", "fn plain() {}", 1)
        changed_expected = expected(changed_source, reference)
        changed_native = check(root, changed_source, {LINT}, changed_expected, messages=True)
        changed_clippy = check(root, changed_source, {LINT}, changed_expected,
                               messages=True, clippy=True)
        edits(root, (SOURCE, initial_native), (changed_source, changed_native))
        edits(root, (SOURCE, initial_clippy), (changed_source, changed_clippy), clippy=True)

        default_source = SOURCE.replace("#![warn(clippy::unused_async)]",
                                        "", 1)
        default_expected = driver(reference, default_source, {LINT})
        report = check(root, default_source, {LINT}, default_expected, messages=True)
        check(root, default_source, {LINT}, default_expected, messages=True, clippy=True)
        if any(d["code"] == LINT for d in report["diagnostics"]):
            raise ValueError("default allow emitted unused_async")

        denied_source = SOURCE.replace("#![warn(clippy::unused_async)]",
                                       "#![deny(clippy::unused_async)]", 1)
        denied_expected = driver(reference, denied_source, {LINT})
        check(root, denied_source, {LINT}, denied_expected, messages=True)
        check(root, denied_source, {LINT}, denied_expected, messages=True, clippy=True)

        policy_source = """#![allow(dead_code)]
#[allow(clippy::unused_async)]
async fn quiet() {}
#[deny(clippy::unused_async)]
async fn denied() {}
fn main() {}
"""
        policy_expected = driver(reference, policy_source, {LINT})
        require("local suppression and deny levels",
                Counter({Finding(LINT, "main.rs", 5, 1, "error"): 1}),
                locations(policy_expected))
        check(root, policy_source, {LINT}, policy_expected, messages=True)
        check(root, policy_source, {LINT}, policy_expected, messages=True, clippy=True)
        if nagz is not None:
            check_binary(nagz)
            nagz_source = "async fn positive() {}\nasync fn negative() { std::future::ready(()).await; }\nfn main() {}\n"
            (root / "main.rs").write_text(nagz_source)
            env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
            reference = subprocess.run(
                [nagz, "--threads", "1", "-Wclippy::unused_async"], cwd=root,
                env=env, capture_output=True, text=True, timeout=60)
            pinned = parse_nagz(reference.returncode, reference.stdout, reference.stderr)
            wanted = Counter({Finding(LINT, "main.rs", 1, 1, "warning"): 1})
            require("pinned nagz written async control", wanted, pinned)
            scanned = subprocess.run(
                [BINARY, root, "--compat=nagz", "-Wclippy::unused_async", "--message-format=json"],
                env=env, capture_output=True, timeout=180)
            observed = parse_whippy(scanned.returncode, scanned.stdout, profile=True)
            require("Whippy nagz written async control", pinned,
                    Counter({site: count for site, count in observed.items() if site.lint == LINT}))
    print("Pinned written async function locations and served reversal matched.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nagz", type=Path, default=os.environ.get("WHIPPY_NAGZ") or None)
    arguments = parser.parse_args()
    main(arguments.nagz.resolve() if arguments.nagz else None)
