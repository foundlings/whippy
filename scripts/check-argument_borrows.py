"""Compare written borrow and owned-parameter controls with pinned Clippy."""
import json
from pathlib import Path
import os
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import BINARY, check, driver, edits, locations, package, require

SHORT_NAMES = (
    "op_ref",
    "unnecessary_mut_passed",
    "needless_borrows_for_generic_args",
    "ptr_arg",
    "owned_cow",
    "boxed_local",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::op_ref, clippy::unnecessary_mut_passed, clippy::needless_borrows_for_generic_args, clippy::ptr_arg, clippy::owned_cow, clippy::boxed_local)]
use std::borrow::Cow;
use std::process::Command;
fn op_ref() { let _ = &5 - &6; }
fn take(_: &i32) {}
fn takes_ref(_: &i32) {}
fn mut_pass(x: &mut i32) { take(&mut x.clone()); takes_ref(&mut 42); take(&*x); }
fn generic_borrow() { let _ = Command::new("ls").args(&["-a", "-l"]).status().unwrap(); }
type Items = Vec<u8>;
fn alias_arg(value: &Items) -> usize { value.len() }
fn slice_arg(value: &Vec<u8>) -> usize { value.len() }
fn cow_arg(value: Cow<'_, String>) -> usize { value.len() }
fn boxed_arg(value: Box<i32>) -> i32 { *value }
fn indexed_box(value: Box<u32>) {}
fn clean_vec(value: Vec<u8>) -> usize { value.len() }
fn escaping_box(value: Box<i32>) -> Box<i32> { value }
fn clean_cow(value: Cow<'_, str>) -> usize { value.len() }
fn borrowed_cow(value: Cow<'_, str>) -> usize { value.len() }
fn clean_box(value: Box<i32>) -> usize { std::mem::size_of_val(&*value) }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
use std::borrow::Cow;
type Items = Vec<u8>;
use std::process::Command;
fn take(_: &i32) {}
fn slice_arg(value: &[u8]) -> usize { value.len() }
fn cow_arg(value: Cow<'_, str>) -> usize { value.len() }
fn boxed_arg(value: &i32) -> i32 { *value }
fn escaping_box(value: Box<i32>) -> Box<i32> { value }
fn alias_arg(value: &Items) -> usize { value.len() }
fn borrowed_cow(value: Cow<'_, str>) -> usize { value.len() }
fn main() {}
'''


GENERIC_BORROW = "clippy::needless_borrows_for_generic_args"
DEMAND_SOURCE = r"""#![allow(dead_code)]
#![warn(clippy::needless_borrows_for_generic_args)]
use std::process::Command;
fn copy<T: Copy>(_: T) {}
fn accepts_mut(_: &mut u32) {}
fn named_argument(value: u32) { copy(&value); }
fn value_argument(value: u32) {
    DEMAND_CALLS
}
fn mutable_argument(mut value: u32) { accepts_mut(&mut value); }
fn command_value() { Command::new("git").args(["status"]); }
fn command_borrow() { Command::new("git").args(&["status"]); }
#[clippy::msrv = "1.52.0"]
fn older_command() { Command::new("git").args(&["status"]); }
struct LocalCommand;
impl LocalCommand { fn args(&self, _: &[&str]) {} }
fn local_command() { LocalCommand.args(&["status"]); }
fn main() {}
""".replace("DEMAND_CALLS", "copy(value);\n    " * 160)


def check_generic_demand(root):
    reference = driver(root.parent, DEMAND_SOURCE, {GENERIC_BORROW})
    expected_lines = {number for number, line in enumerate(DEMAND_SOURCE.splitlines(), 1)
                      if line.startswith(("fn named_argument", "fn command_borrow"))}
    require("demand fixture exact positive lines", expected_lines,
            {site.line for site in locations(reference)})
    report = check(root, DEMAND_SOURCE, {GENERIC_BORROW}, reference, clippy=True)
    measured = subprocess.run(
        [BINARY, root, "--compat=clippy", "--message-format=json"], capture_output=True,
        timeout=180, env=dict(os.environ, WHIPPY_METRICS="1", WHIPPY_CACHE_DIR="",
                              CARGO_NET_OFFLINE="true"))
    observed = json.loads(measured.stdout)
    if measured.returncode != 0 or observed != report:
        changed = [key for key in report if observed.get(key) != report[key]]
        raise ValueError(("scanner metrics changed the demand fixture report",
                          measured.returncode, changed))
    prefix = b"whippy.scanner.v1 "
    record, = [json.loads(line.removeprefix(prefix)) for line in measured.stderr.splitlines()
               if line.startswith(prefix)]
    print("Generic-borrow demand extraction:", record["fact_extraction_ns"], "ns")


def configured(level):
    attribute = "#![warn(" + ", ".join("clippy::" + name for name in SHORT_NAMES) + ")]"
    replacement = "#![" + level + "(" + ", ".join("clippy::" + name for name in SHORT_NAMES) + ")]"
    return SOURCE.replace(attribute, replacement, 1)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory).resolve())
        check_generic_demand(root)
        expected = driver(root.parent, SOURCE, NAMES)
        observed = {site.lint for site in locations(expected)}
        require("one original positive for every requested lint", NAMES, observed)
        clean_expected = driver(root.parent, CLEAN, NAMES)
        if locations(clean_expected):
            raise ValueError(("clean original controls", locations(clean_expected)))
        for clippy in (False, True):
            original = check(root, SOURCE, NAMES, expected, clippy=clippy)
            cleaned = check(root, CLEAN, NAMES, clean_expected, clippy=clippy)
            edits(root, (SOURCE, original), (CLEAN, cleaned), clippy=clippy)
            for level in ("allow", "deny"):
                changed = configured(level)
                changed_driver = driver(root.parent, changed, NAMES)
                changed_sites = locations(changed_driver)
                if level == "allow" and changed_sites:
                    raise ValueError(("suppression", changed_sites))
                if level == "deny" and (not changed_sites or any(site.level != "error" for site in changed_sites)):
                    raise ValueError(("escalation", changed_sites))
                check(root, changed, NAMES, changed_driver, clippy=clippy)


if __name__ == "__main__":
    main()
