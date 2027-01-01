"""Compare written field projections and nested exits with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, package, primary_ranges, require

FIELD = "clippy::used_underscore_binding"
ELSE = "clippy::redundant_else"
FIELDS = """#![warn(clippy::used_underscore_binding)]
use std::marker::PhantomData;
struct Point<'a> {
    _data: &'a mut (u8,u8),
    __skip: u8,
    _marker: PhantomData<u8>,
    #[allow(clippy::used_underscore_binding)]
    _allowed: u8,
}
fn main() {
    let mut first = (0,0);
    let mut second = (1,2);
    let mut point = Point { _data: &mut first, __skip: 0, _marker: PhantomData, _allowed: 1 };
    point._data;
    point._data = &mut second;
    *point._data;
    *point._data = (3,4);
    (*point._data).0 = 1;
    point._data.0 = 2;
    point.__skip;
    point._marker;
    point._allowed;
    let mut _local = 0;
    _local = 1;
}
"""
BLOCKS = """#![warn(clippy::redundant_else)]
fn work() {}
fn demo(c: bool) {
    if c { { work(); return; } } else { work(); }
    loop {
        if c { { break } } else { work(); }
        if c { { continue; } } else { work(); }
        break;
    }
    if c { { work(); } } else { work(); }
    if c { 'out: { break 'out; } } else { work(); }
    if c { async { return; }; } else { work(); }
    if c { let _ = || { return; }; } else { work(); }
}
fn main() {}
"""


def compare(folder, root, lint, source, count):
    spans, fixes = Counter(), Counter()
    names = {lint}
    expected = driver(folder, source, names, primary_ranges=spans, suggestions=fixes)
    require("pinned count", count, expected.total())
    if lint == FIELD:
        require("driver suggestions", Counter(), fixes)
    else:
        require("pinned branch suggestions", count, fixes.total())
    report = check(root, source, names, expected, messages=True, clippy=True)
    require("full primary ranges", spans, primary_ranges(report, names))
    actual = Counter(
        (Finding(lint, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == lint
        for group in scan_groups(row, lambda path: path)
    )
    require("exact replacements and applicability", fixes, actual)
    return source, report


def check_external_field(root):
    dependency = root / "other"
    dependency.mkdir()
    (dependency / "Cargo.toml").write_text(
        '[package]\nname="other"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    (dependency / "lib.rs").write_text("pub struct Remote { pub _data: u32 }\n")
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text() + '[dependencies]\nother={ path="other" }\n')
    lock = root / "Cargo.lock"
    lock.write_text(lock.read_text() +
                    'dependencies=["other"]\n[[package]]\nname="other"\nversion="0.1.0"\n')
    source = """#![warn(clippy::used_underscore_binding)]
fn main() {
    let point = other::Remote { _data: 0 };
    point._data;
}
"""
    for name, missing in (("_data", False), ("_missing", True)):
        text = source.replace("point._data", "point." + name)
        report = check(root, text, {FIELD}, Counter(), clippy=True)
        unanswered = any(gap["kind"] == "unanswered" and gap["path"] == "main.rs"
                         for gap in report["configuration_gaps"])
        require("foreign versus unresolved field", missing, unanswered)


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        check_external_field(package(Path(directory).resolve()))
    for lint, source, count, removed in (
        (FIELD, FIELDS, 6, "point._data;"),
        (ELSE, BLOCKS, 3, "return;"),
    ):
        with TemporaryDirectory(dir="scratch") as directory:
            folder = Path(directory).resolve()
            root = package(folder)
            before = compare(folder, root, lint, source, count)
            changed = source.replace(removed, "", 1)
            after = compare(folder, root, lint, changed, count - 1)
            edits(root, before, after, before, clippy=True)


if __name__ == "__main__":
    main()
