"""Compare written item placement and declaration checks with Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

NAMES = {f"clippy::{name}" for name in (
    "items_after_statements", "items_after_test_module", "manual_non_exhaustive",
    "partialeq_ne_impl", "struct_excessive_bools", "init_numbered_fields",
    "trailing_empty_array",
)}

SOURCE = """#![allow(dead_code, unused)]
#![warn(clippy::items_after_statements, clippy::struct_excessive_bools, clippy::trailing_empty_array)]
#![deny(clippy::partialeq_ne_impl)]
pub fn paint() {
    let tone = 17;
    const SATURATION: u8 = 24;
    #[allow(clippy::items_after_statements)]
    fn adjust() {}
    let _ = tone + SATURATION;
}
fn orderly() {
    const OFFSET: u8 = 8;
    let _ = OFFSET;
}
pub struct Palette { pub shade: u8, marker: () }
pub struct Band(pub u8, ());
struct PrivateBand(pub u8, ());
pub struct Complete { pub shade: u8, pub marker: () }
#[allow(clippy::manual_non_exhaustive)]
pub struct Opaque(pub u8, ());
pub enum Spectrum { Visible, #[doc(hidden)] Spare }
#[non_exhaustive]
pub enum Signal { Present, #[doc(hidden)] Spare }
struct Device;
impl core::cmp::PartialEq for Device {
    fn eq(&self, _: &Self) -> bool { true }
    fn ne(&self, _: &Self) -> bool { false }
}
trait Switch { fn ne(&self); }
impl Switch for Device { fn ne(&self) {} }
struct Other;
impl PartialEq for Other {
    fn eq(&self, _: &Self) -> bool { true }
    #[allow(clippy::partialeq_ne_impl)]
    fn ne(&self, _: &Self) -> bool { false }
}
struct Lamps(bool, bool, bool, bool);
struct Keys { a: bool, b: bool, c: bool, d: bool }
struct Fewer(bool, bool, bool, u8);
#[repr(C)]
struct Foreign(bool, bool, bool, bool);
#[allow(clippy::struct_excessive_bools)]
struct Controls(bool, bool, bool, bool);
struct Position(u8, u8);
fn locate() {
    let _ = Position { 0: 1, 1: 2 };
    let point = Position(1, 2);
    let _ = Position { 0: 3, ..point };
    #[allow(clippy::init_numbered_fields)]
    let _ = Position { 0: 4, 1: 5 };
}
struct Buffer { header: u16, bytes: [u8; 0] }
struct Packet(u16, [u8; 0]);
struct Prefix([u8; 0], u16);
#[repr(C)]
struct Interop([u8; 0]);
#[allow(clippy::trailing_empty_array)]
struct Reserved([u8; 0]);
fn main() {}
"""

TEST_SOURCE = """#![allow(dead_code)]
mod scoped {
    #[allow(clippy::items_after_test_module)]
    #[cfg(test)]
    mod hidden {}
    fn quiet() {}
}
mod ordered {
    fn first() {}
    #[cfg(test)]
    mod tests {}
}
fn before() {}
#[cfg(test)]
mod verify {
    #[test]
    fn basic() {}
}
fn after() {}
"""

EDITS = {
    "    const SATURATION: u8 = 24;": "",
    "let _ = tone + SATURATION;": "let _ = tone;",
    "pub shade: u8, marker: ()": "pub shade: u8, pub marker: ()",
    "pub struct Band(pub u8, ());": "pub struct Band(pub u8, pub ());",
    "pub enum Spectrum { Visible, #[doc(hidden)] Spare }": "pub enum Spectrum { Visible, Spare }",
    "    fn ne(&self, _: &Self) -> bool { false }\n}\ntrait": "}\ntrait",
    "struct Lamps(bool, bool, bool, bool);": "struct Lamps(bool, bool, bool, u8);",
    "struct Keys { a: bool, b: bool, c: bool, d: bool }": "struct Keys { a: bool, b: bool, c: bool, d: u8 }",
    "Position { 0: 1, 1: 2 }": "Position(1, 2)",
    "header: u16, bytes: [u8; 0]": "header: u16, bytes: [u8; 1]",
    "struct Packet(u16, [u8; 0]);": "struct Packet(u16, [u8; 1]);",
}


def pin(text, lint, token, level="warning"):
    matching = [(line, source.index(token) + 1)
                for line, source in enumerate(text.splitlines(), 1) if token in source]
    (line, column), = matching
    return Finding(f"clippy::{lint}", "main.rs", line, column, level)


def test_driver(directory, source_text):
    source = directory / "main.rs"
    source.write_text(source_text)
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--test", "--emit=metadata", "--error-format=json",
         "--out-dir", directory, source], timeout=180, capture_output=True,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)), check=True)
    findings = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        if not message["code"] or message["code"]["code"] not in NAMES:
            continue
        primary = [span for span in message["spans"] if span["is_primary"]]
        # This diagnostic has one primary span for the module and each following item.
        first = min(primary, key=lambda span: span["byte_start"])
        if Path(first["file_name"]) != source:
            raise ValueError(first)
        site = Finding(message["code"]["code"], "main.rs", first["line_start"],
                       first["column_start"], message["level"])
        findings[(site, message["message"])] += 1
    return findings


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        expected = driver(directory, SOURCE, NAMES)
        # The suppressed override has an identical body, so use the observed unique
        # function signature location in the first implementation for the pin.
        equal = Finding("clippy::partialeq_ne_impl", "main.rs", 27, 5, "error")
        pins = Counter([
            pin(SOURCE, "items_after_statements", "const SATURATION:"),
            pin(SOURCE, "manual_non_exhaustive", "pub struct Palette"),
            pin(SOURCE, "manual_non_exhaustive", "pub struct Band"),
            pin(SOURCE, "manual_non_exhaustive", "pub enum Spectrum"),
            equal,
            pin(SOURCE, "struct_excessive_bools", "struct Lamps"),
            pin(SOURCE, "struct_excessive_bools", "struct Keys"),
            pin(SOURCE, "init_numbered_fields", "Position { 0: 1"),
            pin(SOURCE, "trailing_empty_array", "struct Buffer"),
            pin(SOURCE, "trailing_empty_array", "struct Packet"),
        ])
        require("driver primary locations and levels", pins, locations(expected))
        edited = SOURCE
        for old, new in EDITS.items():
            edited = edited.replace(old, new)
        edited_expected = driver(directory, edited, NAMES)
        require("edited driver quiet", Counter(), edited_expected)
        test_expected = test_driver(directory, TEST_SOURCE)
        require("test module driver", Counter([
            pin(TEST_SOURCE, "items_after_test_module", "mod verify"),
        ]), locations(test_expected))
        test_edited = TEST_SOURCE.replace("fn after() {}\n", "")
        test_edited_expected = test_driver(directory, test_edited)
        require("edited test module driver quiet", Counter(), test_edited_expected)

        first = check(root, SOURCE, NAMES, expected)
        changed = check(root, edited, NAMES, edited_expected)
        edits(root, (SOURCE, first), (edited, changed))

        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("test=false", "test=true"))
        first = check(root, TEST_SOURCE, NAMES, test_expected)
        changed = check(root, test_edited, NAMES, test_edited_expected)
        edits(root, (TEST_SOURCE, first), (test_edited, changed))
        print("All seven item checks match pinned Clippy sites and served edits.")


if __name__ == "__main__":
    main()
