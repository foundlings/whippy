"""Compare written binding diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import os
import subprocess

from rule_controls import Finding, check, driver, edits, locations, package, require

MANY = "clippy::many_single_char_names"
NAMES = {
    "clippy::just_underscores_and_digits",
    "clippy::duplicate_underscore_argument",
    "clippy::let_with_type_underscore",
    "clippy::disallowed_names",
    MANY,
    "clippy::redundant_pattern",
}

SOURCE = """#![allow(unused)]
#![warn(clippy::many_single_char_names)]
#![deny(clippy::redundant_pattern)]
struct Packet { foo: u8, _8: u8 }
mod markers {
    #[allow(non_upper_case_globals)]
    pub const baz: u8 = 7;
}
fn pair(packet: u8, _packet: u8) {}
fn no_pair(_packet: u8, packet: u8, __packet: u8) {}
fn destructure((packet, _packet): (u8, u8)) {}
fn sample(packet: Packet, _4: u8) {
    let __ = 0;
    let _7_value = packet._8;
    let Packet { foo: payload, _8: amount } = packet;
    let (ref mut foo, quux) = (payload, amount);
    let explicit: _ = 2;
    let nested: [_; 1] = [2];
    let mut payload @ _ = explicit;
    match payload { markers::baz => {}, number @ 1 => {}, _ => {} }
}
fn threshold(a: u8, b: u8, c: u8, d: u8) {
    fn independent(e: u8) {}
    { let f = 1; }
    { let f = 2; }
}
fn below(a: u8, b: u8, c: u8) {
    fn inner(d: u8, e: u8) {}
    let a = 1;
}
#[allow(clippy::just_underscores_and_digits, clippy::duplicate_underscore_argument,
        clippy::let_with_type_underscore, clippy::disallowed_names,
        clippy::many_single_char_names, clippy::redundant_pattern)]
fn suppressed(a: u8, b: u8, c: u8, d: u8, e: u8, _e: u8) {
    let _5: _ = 1;
    let foo @ _ = 0;
}
fn main() {}
"""


def many_sites(directory, source):
    """Clippy gives this diagnostic multiple primary spans. Use its first."""
    path = directory / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", directory, path], timeout=180, capture_output=True,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)), check=True)
    sites = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        if message["code"] and message["code"]["code"] == MANY:
            primary = [span for span in message["spans"] if span["is_primary"]]
            first, *_ = primary
            if len(primary) != 5 or Path(first["file_name"]) != path:
                raise ValueError(primary)
            site = Finding(MANY, "main.rs", first["line_start"], first["column_start"], message["level"])
            sites[site, message["message"]] += 1
    return sites


def oracle(directory, source):
    # Demote the unrelated error during the multi-span driver's separate pass.
    return driver(directory, source, NAMES - {MANY}) + many_sites(
        directory, source.replace("deny(clippy::redundant_pattern)", "warn(clippy::redundant_pattern)"))


def pinned(*entries):
    return Counter({Finding("clippy::" + name, "main.rs", line, column, level): count
                    for name, line, column, level, count in entries})


POSITIVES = [
    ("duplicate_underscore_argument", 9, 9, "warning", 1),
    ("just_underscores_and_digits", 12, 27, "warning", 1),
    ("just_underscores_and_digits", 13, 9, "warning", 1),
    ("disallowed_names", 16, 18, "warning", 1),
    ("disallowed_names", 16, 23, "warning", 1),
    ("let_with_type_underscore", 17, 5, "warning", 1),
    ("redundant_pattern", 19, 9, "error", 1),
    ("many_single_char_names", 22, 14, "warning", 2),
]


def main():
    with TemporaryDirectory() as scratch:
        directory = Path(scratch)
        root = package(directory)
        changed = SOURCE.replace("let explicit: _", "let explicit: u8").replace(
            "let f = 1", "let first = 1")
        original_sites = oracle(directory, SOURCE)
        changed_sites = oracle(directory, changed)
        require("pinned original driver sites", pinned(*POSITIVES), locations(original_sites))
        require("pinned edited driver sites",
                pinned(*POSITIVES[:5], POSITIVES[6], (*POSITIVES[7][:4], 1)),
                locations(changed_sites))
        original_report = check(root, SOURCE, NAMES, original_sites)
        changed_report = check(root, changed, NAMES, changed_sites)
        check(root, SOURCE, NAMES, original_sites, clippy=True)
        check(root, changed, NAMES, changed_sites, clippy=True)
        edits(root, (SOURCE, original_report), (changed, changed_report))
    print("Binding diagnostics and served edit reversal agree")


if __name__ == "__main__":
    main()
