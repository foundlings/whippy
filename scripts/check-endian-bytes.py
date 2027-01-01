"""Check stable endian byte restrictions against pinned UI and original Clippy controls."""
from collections import Counter
from pathlib import Path
import tempfile

from clippy_index import load_index
from rule_controls import Finding, check, driver, edits, locations, package, require

LINTS = {
    "clippy::big_endian_bytes",
    "clippy::host_endian_bytes",
    "clippy::little_endian_bytes",
}
FIXTURES = {
    "clippy::big_endian_bytes": "ui/big_endian_bytes.rs",
    "clippy::host_endian_bytes": "ui/host_endian_bytes.rs",
    "clippy::little_endian_bytes": "ui/little_endian_bytes.rs",
}
STABLE_LINES = {
    *range(12, 18), *range(19, 25), 27, 28,
    *range(31, 37), *range(38, 44), 46, 47, 52, 53,
    58, 59, 60, 61, 66, 67, 68, 69,
}
EXTENDED_LINES = {74, 75, 76, 77}
MACRO_LINES = {26, 29, 45, 48, 83, 84}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::big_endian_bytes, clippy::host_endian_bytes, clippy::little_endian_bytes)]
type Word = u32;
trait Custom {
    fn to_be_bytes(self) -> [u8; 4];
    fn from_be_bytes(bytes: [u8; 4]) -> Self;
}
impl Custom for u32 {
    fn to_be_bytes(self) -> [u8; 4] { [0; 4] }
    fn from_be_bytes(_: [u8; 4]) -> Self { 0 }
}
struct Local;
impl Local {
    fn to_be_bytes(&self) -> [u8; 4] { [0; 4] }
    fn from_be_bytes(_: [u8; 4]) -> Self { Self }
}
mod shadow { pub fn to_be_bytes() {} }
fn positive(value: u32) {
    let _ = value.to_be_bytes();
    let _ = value.to_ne_bytes();
    let _ = value.to_le_bytes();
    let _ = u32::from_be_bytes([0; 4]);
    let _ = u32::from_ne_bytes([0; 4]);
    let _ = u32::from_le_bytes([0; 4]);
    let _ = u32::to_be_bytes;
    let _ = u32::from_be_bytes;
    let _ = u32::to_ne_bytes;
    let _ = u32::from_ne_bytes;
    let _ = u32::to_le_bytes;
    let _ = u32::from_le_bytes;
    let _ = Word::from_be_bytes([0; 4]);
    let _ = Word::from_ne_bytes([0; 4]);
    let _ = Word::from_le_bytes([0; 4]);
}
fn quiet(value: u32, local: Local) {
    let _ = <u32 as Custom>::to_be_bytes(value);
    let _ = <u32 as Custom>::from_be_bytes;
    let _ = local.to_be_bytes();
    let _ = Local::from_be_bytes;
    shadow::to_be_bytes();
}
#[allow(clippy::big_endian_bytes)]
fn allowed(value: u32) { let _ = value.to_be_bytes(); }
#[deny(clippy::little_endian_bytes)]
fn denied(value: u32) { let _ = value.to_le_bytes(); }
fn main() {}
'''
DEFAULT_DISABLED = "fn main() { let _ = 1u32.to_be_bytes(); let _ = u32::from_be_bytes([0; 4]); }\n"


def source_position(text, line, needle):
    lines = text.splitlines()
    value = lines[line - 1]
    start = value.find(needle)
    if start < 0:
        raise ValueError(f"missing control {needle!r} on line {line}")
    return line, start + 1


def direct_expected(text):
    expected = Counter()
    rows = [
        (19, "to_be_bytes", "clippy::big_endian_bytes", "warning"),
        (20, "to_ne_bytes", "clippy::host_endian_bytes", "warning"),
        (21, "to_le_bytes", "clippy::little_endian_bytes", "warning"),
        (22, "from_be_bytes", "clippy::big_endian_bytes", "warning"),
        (23, "from_ne_bytes", "clippy::host_endian_bytes", "warning"),
        (24, "from_le_bytes", "clippy::little_endian_bytes", "warning"),
        (25, "to_be_bytes", "clippy::big_endian_bytes", "warning"),
        (26, "from_be_bytes", "clippy::big_endian_bytes", "warning"),
        (27, "to_ne_bytes", "clippy::host_endian_bytes", "warning"),
        (28, "from_ne_bytes", "clippy::host_endian_bytes", "warning"),
        (29, "to_le_bytes", "clippy::little_endian_bytes", "warning"),
        (30, "from_le_bytes", "clippy::little_endian_bytes", "warning"),
        (31, "from_be_bytes", "clippy::big_endian_bytes", "warning"),
        (32, "from_ne_bytes", "clippy::host_endian_bytes", "warning"),
        (33, "from_le_bytes", "clippy::little_endian_bytes", "warning"),
        (45, "to_le_bytes", "clippy::little_endian_bytes", "error"),
    ]
    return Counter(Finding(lint, "main.rs", *source_position(text, line, name), level)
                   for line, name, lint, level in rows)


def main():
    refs = load_index()
    for lint, path in FIXTURES.items():
        sites = Counter((site.line, site.column) for row in refs for site in row.sites
                        if site.lint == lint and site.path == path)
        stable = Counter((line, column) for (line, column) in sites if line in STABLE_LINES)
        extended = Counter((line, column) for (line, column) in sites if line in EXTENDED_LINES)
        macros = Counter((line, column) for (line, column) in sites if line in MACRO_LINES)
        quiet_external = Counter((line, column) for (line, column) in sites if line in {81, 82})
        require(f"48 pinned sites for {lint}", 48, sites.total())
        require(f"38 stable pinned site multiplicities for {lint}", 38, stable.total())
        require(f"38 stable pinned sites for {lint}", STABLE_LINES, set(line for line, _ in stable))
        require(f"4 extended float sites for {lint}", 4, extended.total())
        require(f"extended float site lines for {lint}", EXTENDED_LINES,
                set(line for line, _ in extended))
        require(f"6 macro sites for {lint}", 6, macros.total())
        require(f"macro site lines for {lint}", MACRO_LINES, set(line for line, _ in macros))
        require(f"external macro definition names stay quiet for {lint}", Counter(), quiet_external)

    with tempfile.TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        expected = direct_expected(SOURCE)
        original_driver = driver(folder, SOURCE, LINTS)
        require("source method, type-relative call, value, alias and scope controls",
                expected, locations(original_driver))
        disabled_driver = driver(folder, DEFAULT_DISABLED, LINTS)
        require("default-disabled driver control", Counter(), locations(disabled_driver))
        edited = SOURCE.replace("value.to_be_bytes();", "value.to_ne_bytes();", 1)
        edited_driver = driver(folder, edited, LINTS)
        for clippy in (False, True):
            original = check(root, SOURCE, LINTS, original_driver, clippy=clippy)
            check(root, DEFAULT_DISABLED, LINTS, disabled_driver, clippy=clippy)
            changed = check(root, edited, LINTS, edited_driver, clippy=clippy)
            edits(root, (SOURCE, original), (edited, changed), clippy=clippy)
    print("114 stable indexed sites retained; direct controls and served reversal matched")


if __name__ == "__main__":
    main()
