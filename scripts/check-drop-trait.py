"""Compare original Drop syntax controls with rustc, Clippy and Whippy."""
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import tempfile

from rule_controls import Finding, check, edits, locations, package, require

NAMES = {"drop_bounds", "dyn_drop"}
SOURCE = '''#![allow(dead_code)]
#![warn(drop_bounds, dyn_drop)]
fn inline<T: Drop>() {} // drop_bounds
fn where_bound<T>() where T: core::ops::Drop {} // drop_bounds
fn borrowed(_value: &dyn std::ops::Drop) {} // dyn_drop
type Boxed = Box<dyn core::ops::Drop + Send>; // dyn_drop
#[deny(drop_bounds)] fn denied_bound<T: Drop>() {} // drop_bounds deny
#[deny(dyn_drop)] fn denied_object(_value: &dyn Drop) {} // dyn_drop deny
mod lookalike { pub trait Drop {} }
fn local_bound<T: lookalike::Drop>() {}
fn local_object(_value: &dyn lookalike::Drop) {}
struct Concrete;
impl std::ops::Drop for Concrete { fn drop(&mut self) {} }
fn opaque() -> impl std::ops::Drop { Concrete }
fn unrelated<T: Send>() {}
#[allow(drop_bounds)] fn allowed_bound<T: Drop>() {}
#[expect(drop_bounds)] fn expected_bound<T: Drop>() {}
#[allow(dyn_drop)] fn allowed_object(_value: &dyn Drop) {}
#[expect(dyn_drop)] type ExpectedObject = Box<dyn Drop>;
fn main() {}
'''
EDITED = SOURCE.replace("fn inline<T: Drop>() {} // drop_bounds",
                        "fn inline<T: Send>() {}")


def expected(source, level="warning"):
    result = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        for lint in NAMES:
            if f"// {lint}" in line:
                path = re.search(r"(?:core|std)::ops::Drop|\bDrop\b", line)
                if path is None:
                    raise ValueError((line_number, line))
                column = path.start() + 1
                severity = "error" if f"// {lint} deny" in line else level
                result[Finding(lint, "main.rs", line_number, column, severity)] += 1
    return result


def rustc_driver(directory, source, executable, edition, options=()):
    path = directory / "main.rs"
    path.write_text(source)
    result = subprocess.run(
        [executable, f"--edition={edition}", *options, "--emit=metadata",
         "--error-format=json", "--out-dir", str(directory), str(path)],
        capture_output=True, timeout=180)
    findings = Counter()
    for line in result.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code and code["code"] in NAMES:
            primary = min((span for span in message["spans"] if span["is_primary"]),
                          key=lambda span: (span["line_start"], span["column_start"]))
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    return findings


def clippy_driver(directory, source, edition, options=()):
    return rustc_driver(directory, source, "clippy-driver", edition, options)


def verify_controls(root, folder, source, edition):
    pinned_rustc = rustc_driver(folder, source, "rustc", edition)
    pinned_clippy = clippy_driver(folder, source, edition)
    require("pinned rustc and Clippy controls", locations(pinned_rustc),
            locations(pinned_clippy))
    wanted = expected(source)
    require("independent pinned source sites", wanted, locations(pinned_rustc))
    for profile in (False, True):
        served = check(root, source, NAMES, pinned_clippy, clippy=profile)
        if locations(pinned_clippy) != locations(served):
            raise ValueError((edition, profile, locations(pinned_clippy),
                              locations(served)))
    return pinned_clippy


def main():
    for edition in (2021, 2024):
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = package(folder, edition=edition)
            initial = verify_controls(root, folder, SOURCE, edition)
            changed = verify_controls(root, folder, EDITED, edition)
            for profile in (False, True):
                edits(root, (SOURCE, check(root, SOURCE, NAMES, initial,
                                           clippy=profile)),
                      (EDITED, check(root, EDITED, NAMES, changed,
                                     clippy=profile)), clippy=profile)


if __name__ == "__main__":
    main()
