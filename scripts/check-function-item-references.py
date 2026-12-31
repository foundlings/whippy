"""Compare pointer-formatted function item references against pinned Rust drivers."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

LINT = "function_item_references"
NAMES = {LINT}
SOURCE = '''#![allow(unused)]
#![warn(function_item_references)]
fn value() -> i32 { 3 }
struct Local;
impl Local { fn value() -> i32 { 5 } }
fn main() {
    println!("{:p}", &value);
    print!("{:p}", &Local::value);
    let _ = format!("{:p}", &mut value);
    let item = value;
    let _ = format!("{:p}", &item);
    let reference = &value;
    println!("{reference:p}");
    println!("{:p}", reference);
    println!("{slot:p}", slot = &value);
    println!("{:p}", value as fn() -> i32);
    let pointer: fn() -> i32 = value;
    println!("{:p}", &pointer);
    println!("{:p}", &7_i32);
    let _ = &value;
    macro_rules! println { ($($piece:tt)*) => {} }
    println!("{:p}", &value);
}
'''
SPANS = Counter({
    (7, 22, 28): 1,
    (8, 20, 33): 1,
    (9, 29, 39): 1,
    (11, 29, 34): 1,
    (13, 15, 28): 1,
    (14, 22, 31): 1,
    (15, 33, 39): 1,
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
        edit = SOURCE.replace("let item = value;", "let item: fn() -> i32 = value;")
        edited_spans = SPANS - Counter({(11, 29, 34): 1})
        edited_reference = reference(folder, edit, edited_spans)
        for level in ("warn", "deny", "allow", "expect"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            spans = SPANS if level in ("warn", "deny") else Counter()
            expected = reference(folder, source, spans)
            for clippy in (False, True):
                scan(root, source, expected, spans, clippy)
        for clippy in (False, True):
            baseline = scan(root, SOURCE, original, SPANS, clippy)
            changed = scan(root, edit, edited_reference, edited_spans, clippy)
            edits(root, (SOURCE, baseline), (edit, changed), clippy=clippy)


if __name__ == "__main__":
    main()
