"""Compare written c_void return types against both pinned rustc drivers."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

LINT = "c_void_returns"
NAMES = {LINT}
SOURCE = """#![allow(unused)]
#![warn(c_void_returns)]
use core::ffi::c_void as Opaque;
type Alias = Opaque;
extern "C" fn defined() -> Opaque { loop {} }
fn ordinary() -> core::ffi::c_void { loop {} }
unsafe extern "C" {
    fn declared() -> std::ffi::c_void;
    fn pointer() -> *mut Opaque;
}
type Callback = unsafe extern "C" fn() -> Opaque;
type RustCallback = fn() -> Opaque;
fn alias() -> Alias { loop {} }
fn unit() {}
mod local {
    pub struct Opaque;
    fn local() -> Opaque { Opaque }
}
fn main() {}
"""
SPANS = Counter({
    (5, 28, 34): 1,
    (6, 18, 35): 1,
    (8, 22, 38): 1,
    (11, 43, 49): 1,
    (12, 29, 35): 1,
})


def reference(folder, source, spans):
    path = folder / "main.rs"
    path.write_text(source)
    for compiler in ("rustc", "clippy-driver"):
        run = subprocess.run(
            [compiler, "--edition=2024", "--emit=metadata", "--error-format=json",
             "--out-dir", folder, path],
            capture_output=True, text=True, timeout=30,
        )
        observed = Counter()
        for line in run.stderr.splitlines():
            diagnostic = json.loads(line)
            if (diagnostic.get("code") or {}).get("code") == LINT:
                primary, = (span for span in diagnostic["spans"] if span["is_primary"])
                observed[(primary["line_start"], primary["column_start"],
                          primary["column_end"])] += 1
        require(compiler, spans, observed)
    clippy = driver(folder, source, NAMES)
    rustc = driver(folder, source, NAMES, compiler="rustc")
    require("driver locations and levels", locations(rustc), locations(clippy))
    return clippy


def scan(root, source, expected, spans, clippy):
    report = check(root, source, NAMES, expected, messages=True, clippy=clippy)
    observed = Counter((span["line"], span["column"], span["end_column"])
                       for diagnostic in report["diagnostics"] if diagnostic["code"] == LINT
                       for span in diagnostic["primary_spans"])
    require("Whippy full spans", spans, observed)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        original = reference(folder, SOURCE, SPANS)
        edited = SOURCE.replace("ordinary() -> core::ffi::c_void", "ordinary() -> ()")
        edited_spans = SPANS - Counter({(6, 18, 35): 1})
        edited_reference = reference(folder, edited, edited_spans)
        for level in ("warn", "deny", "allow", "expect"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            spans = SPANS if level in ("warn", "deny") else Counter()
            expected = reference(folder, source, spans)
            for clippy in (False, True):
                scan(root, source, expected, spans, clippy)
        for clippy in (False, True):
            baseline = scan(root, SOURCE, original, SPANS, clippy)
            changed = scan(root, edited, edited_reference, edited_spans, clippy)
            edits(root, (SOURCE, baseline), (edited, changed), clippy=clippy)


if __name__ == "__main__":
    main()
