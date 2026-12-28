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
use std::io::BufRead;
fn process() { let _child = std::process::Command::new("x").spawn().unwrap(); }
fn command() { std::process::Command::new("x").arg("-x value"); }
fn input() { let mut line = String::new(); std::io::stdin().read_line(&mut line).unwrap(); let _n: i32 = line.parse().unwrap(); }
fn io_error() { let _ = std::io::Error::new(std::io::ErrorKind::Other, "x"); }
fn joined(base: &std::path::Path) { let _ = base.join("/root"); }
fn extension(path: &std::path::Path) { let _ = path.ends_with(".rs"); }
fn separator() { let _: &str = &std::path::MAIN_SEPARATOR.to_string(); }
'''
CLEAN = r'''#![allow(dead_code, unused_mut)]
use std::io::BufRead;
fn process() { let mut child = std::process::Command::new("x").spawn().unwrap(); child.wait().unwrap(); }
fn command() { std::process::Command::new("x").arg("-x").arg("value"); }
fn input() { let mut line = String::new(); std::io::stdin().read_line(&mut line).unwrap(); let _n: i32 = line.trim_end().parse().unwrap(); }
fn io_error() { let _ = std::io::Error::other("x"); }
fn joined(base: &std::path::Path) { let _ = base.join("root"); }
fn extension(path: &std::path::Path) { let _ = path.extension().is_some_and(|ext| ext == "rs"); }
fn separator() { let _: &str = std::path::MAIN_SEPARATOR_STR; }
'''


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        oracle = driver(root, SOURCE, NAMES)
        clean_oracle = driver(root, CLEAN, NAMES)
        observed = {site.lint for site in locations(oracle)}
        require("pinned driver has each selected rule", NAMES, observed)
        primary = {
            "clippy::zombie_processes": (".spawn()", "warning"),
            "clippy::suspicious_command_arg_space": ('"-x value"', "warning"),
            "clippy::read_line_without_trim": ("line.parse()", "error"),
            "clippy::io_other_error": ("std::io::Error::new", "warning"),
            "clippy::join_absolute_paths": ('"/root"', "warning"),
            "clippy::path_ends_with_ext": ('path.ends_with(".rs")', "warning"),
            "clippy::manual_main_separator_str": ("&std::path::MAIN_SEPARATOR", "warning"),
        }
        expected = Counter()
        for lint, (anchor, level) in primary.items():
            offset = SOURCE.index(anchor)
            expected[Finding(lint, "main.rs", SOURCE.count("\n", 0, offset) + 1, offset - SOURCE.rfind("\n", 0, offset), level)] += 1
        require("exact diagnostic locations, levels, and multiplicity", expected, locations(oracle))
        require("clean negative controls", Counter(), locations(clean_oracle))
        original = check(root, SOURCE, NAMES, oracle)
        changed = check(root, CLEAN, NAMES, clean_oracle)
        edits(root, (SOURCE, original), (CLEAN, changed))
        print("seven pinned findings, seven clean negatives, served edit and reversal")


if __name__ == "__main__":
    main()
