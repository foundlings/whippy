"""Compare eight opt-in diagnostics across Clippy, nagz and Whippy after edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import argparse

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require
from rule_controls import BINARY, driver, locations

POSITIVE = """#![allow(dead_code,unused_imports)]
enum Ink { Blue, Gold }
use self::Ink::*;
mod units { pub fn millimeters() -> i32 { 3 } }
use units::*;
struct Label;
impl Label { fn name(&self) -> &'static str { "label" } }
trait Query { async fn load(&self) -> i32; }
impl Query for Label { async fn load(&self) -> i32 { 42 } }
struct Loan<'a>(&'a u32);
trait Tag {}
impl<'a> Tag for Loan<'a> {}
fn choose(v: i32) -> bool { v == 0 }
fn pick(v: i32) -> i32 {
    if choose(v) { 7 } else if choose(v) { 9 } else { 1 }
}
/// See [reference](https://
/// example.com/guide).
pub fn docs() {}
fn read(p: *const i32) -> i32 { unsafe { *p } }
fn main() { let _ = (Blue, Gold, millimeters()); }
"""
NEGATIVE = """#![allow(dead_code,unused_imports)]
enum Ink { Blue, Gold }
use self::Ink::{Blue, Gold};
mod units { pub fn millimeters() -> i32 { 3 } }
use units::millimeters;
struct Label;
impl Label { fn name() -> &'static str { "label" } }
trait Query { async fn load(&self) -> i32; }
impl Query for Label { async fn load(&self) -> i32 { std::future::ready(42).await } }
struct Loan<'a>(&'a u32);
trait Tag {}
impl Tag for Loan<'_> {}
fn choose(v: i32) -> bool { v == 0 }
fn pick(v: i32) -> i32 {
    if choose(v) { 7 } else if choose(v + 1) { 9 } else { 1 }
}
/// See [reference](https://example.com/guide).
pub fn docs() {}
fn read(p: *const i32) -> i32 {
    // SAFETY: The caller guarantees a readable pointer.
    unsafe { *p }
}
fn main() { let _ = (Blue, Gold, millimeters()); }
"""
ANCHORS = {
    "enum_glob_use": (3, 5),
    "wildcard_imports": (5, 5),
    "unused_self": (7, 22),
    "unused_async_trait_impl": (9, 24),
    "elidable_lifetime_names": (12, 6),
    "same_functions_in_if_condition": (15, 8),
    "doc_broken_link": (17, 9),
    "undocumented_unsafe_blocks": (20, 33),
}
COMPANIONS = {
    "clippy::elidable_lifetime_names": (12, 23),
    "clippy::same_functions_in_if_condition": (15, 32),
}
NAMES = {"clippy::" + name for name in ANCHORS}
FLAGS = ["-W" + name for name in sorted(NAMES)]


def selected(findings):
    return Counter({site: count for site, count in findings.items() if site.lint in NAMES})


def compare(nagz, root, source, *, qualified=False):
    positive = source == POSITIVE
    if qualified:
        source = source.replace("use units::", "use crate::units::")
    (root / "src/main.rs").write_text(source)
    expected = Counter(
        Finding("clippy::" + name, "src/main.rs", line, column, "warning")
        for name, (line, column) in ANCHORS.items() if positive
    )
    pinned = locations(driver(root.parent, source, NAMES - COMPANIONS.keys(), options=FLAGS))
    for lint, point in COMPANIONS.items():
        companions = Counter()
        pinned.update(locations(driver(root.parent, source, {lint}, options=FLAGS,
                                       paired_primary=(lint, companions))))
        require(lint, Counter([point] if positive else []), companions)
    require("Clippy", Counter({site._replace(path="main.rs"): count
                              for site, count in expected.items()}), pinned)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    result = subprocess.run([nagz, "--threads", "1", *FLAGS], cwd=root, env=env,
                            text=True, capture_output=True, timeout=90)
    # The pinned binary skips the crate-qualified module glob.
    nagz_expected = expected.copy()
    if qualified:
        for site in expected:
            if site.lint == "clippy::wildcard_imports":
                del nagz_expected[site]
    require("nagz", nagz_expected, selected(parse_nagz(result.returncode, result.stdout, result.stderr)))
    for mode in ("native", "nagz", "clippy"):
        profile = [] if mode == "native" else ["--compat=" + mode]
        result = subprocess.run([BINARY, ".", *profile, *FLAGS, "--message-format=json"],
                                cwd=root, env=env, capture_output=True, timeout=180)
        findings = parse_whippy(result.returncode, result.stdout, profile=bool(profile))
        require(mode, nagz_expected if mode == "nagz" else expected, selected(findings))
    if (root / "target").exists():
        raise ValueError("unexpected project build output")
    print(f"{qualified=} Clippy={expected.total()} nagz={nagz_expected.total()}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    nagz = parser.parse_args().nagz.resolve()
    check_binary(nagz)
    with TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve() / "probe"
        (root / "src").mkdir(parents=True)
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n')
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="probe"\nversion="0.1.0"\n')
        for qualified in (False, True):
            for source in (POSITIVE, NEGATIVE, POSITIVE):
                compare(nagz, root, source, qualified=qualified)


if __name__ == "__main__":
    main()
