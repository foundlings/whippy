"""Compare direct process, input, I/O, and path calls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

NAMES = {
    "clippy::zombie_processes",
    "clippy::suspicious_command_arg_space",
    "clippy::read_line_without_trim",
    "clippy::io_other_error",
    "clippy::join_absolute_paths",
    "clippy::path_ends_with_ext",
    "clippy::manual_main_separator_str",
}
SOURCE = r'''#![allow(dead_code, unused_mut)]
fn process() { let _child = std::process::Command::new("x").spawn().unwrap(); }
fn command() { std::process::Command::new("x").arg("-x value"); }
fn input() { let mut line = String::new(); std::io::stdin().read_line(&mut line).unwrap(); let _n: i32 = line.parse().unwrap(); }
fn io_error() { let _ = std::io::Error::new(std::io::ErrorKind::Other, "x"); }
fn io_error_alias() { let other = std::io::ErrorKind::Other; let _ = std::io::Error::new(other, "x"); }
fn joined(base: &std::path::Path) { let _ = base.join("/root"); }
fn extension(path: &std::path::Path) { let _ = path.ends_with(".rs"); }
fn separator() { let _: &str = &std::path::MAIN_SEPARATOR.to_string(); }
struct CustomCommand;
impl CustomCommand { fn arg(&self, _: &str) {} }
struct CustomPath;
impl CustomPath { fn join(&self, _: &str) {} fn ends_with(&self, _: &str) {} }
struct CustomError;
impl CustomError { fn new(_: &str) {} }
mod custom_path { pub const MAIN_SEPARATOR: char = '/'; }
fn lookalikes() { CustomCommand.arg("-x value"); CustomPath.join("/root"); CustomPath.ends_with(".rs"); CustomError::new("x"); let _ = &custom_path::MAIN_SEPARATOR.to_string(); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code, unused_mut)]
fn process() { let mut child = std::process::Command::new("x").spawn().unwrap(); child.wait().unwrap(); }
fn command() { std::process::Command::new("x").arg("-x").arg("value"); }
fn input() { let mut line = String::new(); std::io::stdin().read_line(&mut line).unwrap(); let _n: i32 = line.trim_end().parse().unwrap(); }
fn io_error() { let _ = std::io::Error::other("x"); }
fn joined(base: &std::path::Path) { let _ = base.join("root"); }
fn extension(path: &std::path::Path) { let _ = path.extension().is_some_and(|ext| ext == "rs"); }
fn separator() { let _: &str = std::path::MAIN_SEPARATOR_STR; let _ = &std::path::MAIN_SEPARATOR.to_string(); }
struct CustomCommand;
impl CustomCommand { fn arg(&self, _: &str) {} }
struct CustomPath;
impl CustomPath { fn join(&self, _: &str) {} fn ends_with(&self, _: &str) {} }
struct CustomError;
impl CustomError { fn new(_: &str) {} }
mod custom_path { pub const MAIN_SEPARATOR: char = '/'; }
fn lookalikes() { CustomCommand.arg("-x value"); CustomPath.join("/root"); CustomPath.ends_with(".rs"); CustomError::new("x"); let _ = &custom_path::MAIN_SEPARATOR.to_string(); }
fn main() {}
'''


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        oracle = driver(root.parent, SOURCE, NAMES)
        clean_oracle = driver(root.parent, CLEAN, NAMES)
        observed = {site.lint for site in locations(oracle)}
        require("pinned driver has each selected rule", NAMES, observed)
        primary = {
            "clippy::zombie_processes": ("std::process::Command::new(\"x\").spawn().unwrap()", "warning"),
            "clippy::suspicious_command_arg_space": ('"-x value"', "warning"),
            "clippy::read_line_without_trim": ("parse()", "error"),
            "clippy::io_other_error": ("std::io::Error::new", "warning"),
            "clippy::join_absolute_paths": ('"/root"', "warning"),
            "clippy::path_ends_with_ext": ('path.ends_with(".rs")', "warning"),
            "clippy::manual_main_separator_str": ("&std::path::MAIN_SEPARATOR", "warning"),
        }
        expected = Counter()
        for lint, (anchor, level) in primary.items():
            offset = SOURCE.index(anchor)
            expected[Finding(lint, "main.rs", SOURCE.count("\n", 0, offset) + 1, offset - SOURCE.rfind("\n", 0, offset), level)] += 1
        alias_anchor = "std::io::Error::new(other, \"x\")"
        alias_offset = SOURCE.index(alias_anchor)
        expected[Finding("clippy::io_other_error", "main.rs", SOURCE.count("\n", 0, alias_offset) + 1, alias_offset - SOURCE.rfind("\n", 0, alias_offset), "warning")] += 1
        require("exact diagnostic locations, levels, and multiplicity", expected, locations(oracle))
        require("clean negative controls", Counter(), locations(clean_oracle))

        suppressed_source = "#![allow(" + ", ".join(NAMES) + ")]\n" + SOURCE
        suppressed_oracle = driver(root.parent, suppressed_source, NAMES)
        require("allow suppresses every selected finding", Counter(), locations(suppressed_oracle))
        check(root, suppressed_source, NAMES, suppressed_oracle)
        check(root, suppressed_source, NAMES, suppressed_oracle, clippy=True)

        escalated_source = "#![deny(" + ", ".join(NAMES) + ")]\n" + SOURCE
        escalated_oracle = driver(root.parent, escalated_source, NAMES)
        escalated_expected = Counter(
            {Finding(site.lint, site.path, site.line + 1, site.column, "error"): count
             for site, count in expected.items()}
        )
        require("deny escalates every selected finding", escalated_expected, locations(escalated_oracle))
        check(root, escalated_source, NAMES, escalated_oracle)
        check(root, escalated_source, NAMES, escalated_oracle, clippy=True)
        original = check(root, SOURCE, NAMES, oracle)
        changed = check(root, CLEAN, NAMES, clean_oracle)
        edits(root, (SOURCE, original), (CLEAN, changed))
        clippy_original = check(root, SOURCE, NAMES, oracle, clippy=True)
        clippy_changed = check(root, CLEAN, NAMES, clean_oracle, clippy=True)
        edits(root, (SOURCE, clippy_original), (CLEAN, clippy_changed), clippy=True)
        print("seven pinned findings, custom negatives, allow and deny controls, both profiles and served edit reversals")


if __name__ == "__main__":
    main()
