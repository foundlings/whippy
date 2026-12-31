"""Compare trait and inherent async implementation controls with pinned tools."""
from collections import Counter
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from rule_controls import BINARY, check, driver, edits, locations, package
from nagz_differential import Finding, check_binary, parse_nagz, require

LINT = "clippy::unused_async_trait_impl"
INHERENT = {
    Finding(LINT, "main.rs", 25, 5, "warning"),
    Finding(LINT, "main.rs", 26, 5, "warning"),
}
AWAITED = Finding(LINT, "main.rs", 27, 5, "warning")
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
    async fn inherent(&self) -> u32 { 7 } // warn
    async fn nested(&self) -> u32 { let _future = async { std::future::ready(10).await }; 11 } // warn
    async fn awaited(&self) -> u32 { std::future::ready(8).await }
    async fn unfinished(&self) -> u32 { todo!() }
    async fn empty(&self) {}
    #[allow(clippy::unused_async_trait_impl)]
    async fn allowed(&self) -> u32 { 9 }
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
            marked[Finding(LINT, "main.rs", line_number,
                           line.index("async fn") + 1, "warning")] += 1
    actual = locations(messages)
    require("pinned async trait and inherent implementation locations", marked, actual)
    return messages


def whippy_expected(messages, *, compatibility):
    return Counter({(site, message): count for (site, message), count in messages.items()
                    if compatibility or all((site.line, site.column) != (item.line, item.column) for item in INHERENT)})


def private_method_controls(folder, root, nagz):
    prefix = "#![allow(dead_code)]\nstruct Worker;\nimpl Worker { "
    method = "async fn answer(&self) -> usize { "
    def source(body, attribute=""):
        return prefix + attribute + method + body + " } }\nfn main() {}\n"

    literal = source("12")
    awaited = source("std::future::ready(12).await")
    cases = [literal, awaited, source("todo!()"), source("12", f"#[allow({LINT})] ")]
    reports = {None: [], "clippy": [], "nagz": []}
    for text in cases:
        pinned = driver(folder, text, {LINT}, options=[f"-W{LINT}"])
        wanted = Counter({Finding(LINT, "main.rs", 3, 15, "warning"): 1}) if text == literal else Counter()
        require("inherent Clippy control", wanted, locations(pinned))
        if nagz is not None:
            (root / "main.rs").write_text(text)
            run = subprocess.run([nagz, "--threads", "1", f"-W{LINT}"], cwd=root,
                                 env=dict(os.environ, CARGO_NET_OFFLINE="true"),
                                 text=True, capture_output=True, timeout=90)
            findings = parse_nagz(run.returncode, run.stdout, run.stderr)
            require("inherent nagz control", wanted,
                    Counter({site: count for site, count in findings.items() if site.lint == LINT}))
        for profile, states in reports.items():
            clean = check(root, text, {LINT}, pinned if profile else Counter(),
                          options=("--warn", LINT), clippy=profile == "clippy", nagz=profile == "nagz")
            if text in (literal, awaited):
                states.append((text, clean))
    for profile, (before, after) in reports.items():
        compare_served(BINARY, root, folder / f"private-{profile}", root / "main.rs",
                       [before, after, before], profile=profile, options=("--warn", LINT))


def main(nagz=None):
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        if nagz is not None:
            check_binary(nagz)
        private_method_controls(reference, root, nagz)
        original_expected = expected(SOURCE, reference)
        native_expected = whippy_expected(original_expected, compatibility=False)
        compatibility_expected = whippy_expected(original_expected, compatibility=True)
        initial_native = check(root, SOURCE, {LINT}, native_expected, messages=True)
        initial_clippy = check(root, SOURCE, {LINT}, compatibility_expected,
                               messages=True, clippy=True)
        inherent_line = "    async fn inherent(&self) -> u32 { 7 } // warn"
        awaited_line = "    async fn inherent(&self) -> u32 { std::future::ready(7).await }"
        padded_line = inherent_line + " " * (len(awaited_line) - len(inherent_line))
        if len(padded_line.encode()) != len(awaited_line.encode()):
            raise ValueError("same-length edit control was not byte aligned")
        same_length_source = SOURCE.replace(inherent_line, padded_line, 1)
        awaited_source = SOURCE.replace(inherent_line, awaited_line, 1)
        changed_source = SOURCE.replace("async fn value(&self) -> u32 { 4 } // warn",
                                        "fn value(&self) -> impl Future<Output = u32> { std::future::ready(4) }", 1)
        changed_expected = expected(changed_source, reference)
        changed_native_expected = whippy_expected(changed_expected, compatibility=False)
        changed_clippy_expected = whippy_expected(changed_expected, compatibility=True)
        changed_native = check(root, changed_source, {LINT}, changed_native_expected, messages=True)
        changed_clippy = check(root, changed_source, {LINT}, changed_clippy_expected,
                               messages=True, clippy=True)
        edits(root, (SOURCE, initial_native), (changed_source, changed_native))
        edits(root, (SOURCE, initial_clippy), (changed_source, changed_clippy), clippy=True)
        for source in (same_length_source, awaited_source, SOURCE):
            pinned = expected(source, reference)
            expected_clippy = whippy_expected(pinned, compatibility=True)
            expected_native = whippy_expected(pinned, compatibility=False)
            native = check(root, source, {LINT}, expected_native, messages=True)
            clippy = check(root, source, {LINT}, expected_clippy, messages=True, clippy=True)
            check(root, source, {LINT}, expected_clippy, messages=True, nagz=True)
            if source == awaited_source:
                require("direct inherent await is quiet", Counter(),
                        Counter({site: count for site, count in locations(expected_clippy).items()
                                 if site == AWAITED}))
        edit_states = [(source, check(root, source, {LINT},
                                      whippy_expected(expected(source, reference), compatibility=True),
                                      messages=True, clippy=True))
                       for source in (same_length_source, awaited_source, SOURCE)]
        edits(root, (SOURCE, initial_clippy), *edit_states, clippy=True)

        default_source = SOURCE.replace("#![warn(clippy::unused_async_trait_impl)]\n", "", 1)
        default_expected = driver(reference, default_source, {LINT})
        default_intended = whippy_expected(default_expected, compatibility=False)
        report = check(root, default_source, {LINT}, default_intended, messages=True)
        default_compatibility = whippy_expected(default_expected, compatibility=True)
        default_clippy = check(root, default_source, {LINT}, default_compatibility,
                               messages=True, clippy=True)
        if any(d["code"] == LINT for d in report["diagnostics"]):
            raise ValueError("default allow emitted unused_async_trait_impl")

        denied_source = SOURCE.replace("#![warn(clippy::unused_async_trait_impl)]",
                                       "#![deny(clippy::unused_async_trait_impl)]", 1)
        denied_expected = driver(reference, denied_source, {LINT})
        denied_native = whippy_expected(denied_expected, compatibility=False)
        denied_compatibility = whippy_expected(denied_expected, compatibility=True)
        denied_native_report = check(root, denied_source, {LINT}, denied_native, messages=True)
        denied_clippy_report = check(root, denied_source, {LINT}, denied_compatibility,
                                     messages=True, clippy=True)
        edits(root, (SOURCE, initial_clippy), (default_source, default_clippy),
              (denied_source, denied_clippy_report), (SOURCE, initial_clippy), clippy=True)
        edits(root, (SOURCE, initial_native), (default_source, report),
              (denied_source, denied_native_report), (SOURCE, initial_native))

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
            env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
            (root / "main.rs").write_text(SOURCE)
            pinned = subprocess.run([nagz, "--threads", "1", f"-W{LINT}"], cwd=root,
                                    env=env, capture_output=True, text=True, timeout=60)
            nagz_findings = parse_nagz(pinned.returncode, pinned.stdout, pinned.stderr)
            require("pinned nagz inherent and trait controls", locations(original_expected),
                    Counter({site: count for site, count in nagz_findings.items()
                             if site.lint == LINT}))
            check(root, SOURCE, {LINT}, original_expected, nagz=True)
    print("Pinned async trait implementation locations and served reversal matched.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nagz", type=Path, default=os.environ.get("WHIPPY_NAGZ") or None)
    arguments = parser.parse_args()
    main(arguments.nagz.resolve() if arguments.nagz else None)
