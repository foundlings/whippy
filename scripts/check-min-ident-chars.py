"""Compare written identifier lengths with pinned Clippy."""
from collections import Counter
from pathlib import Path
import re
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::min_ident_chars"
SOURCE = '''#![warn(clippy::min_ident_chars)]
#![allow(dead_code, unused_imports, unused_variables, non_camel_case_types, non_snake_case)]

struct Q { a: u32 } // warn Q a
enum Kind { R } // warn R
use std::io::Read as P; // warn P
const B: u32 = 1; // warn B
trait Example { fn t(p: u32); } // warn t p
impl Example for Q {
    fn t(p: u32) {
        let q = p; // warn q
    }
}
#[unsafe(no_mangle)]
extern "C" fn c() {}
#[deny(clippy::min_ident_chars)]
fn critical() {
    let é = 0; // deny é
}
fn process(input: u32) {
    let (p, x, _a) = (1, 2, 3); // warn p
    match input { B => (), _ => () }
}
fn main() {}
'''

NESTED = '''#![warn(clippy::min_ident_chars)]
#![allow(dead_code, unused_variables)]
trait Sample {
    fn count(input: [u8; 0]);
}
impl Sample for () {
    fn count(input: [u8; {
        impl Sample for i32 {
            fn count(input: [u8; 0]) {
                let h = 0;
            }
        }
        let h = 0;
        0
    }]) {
        let h = 0;
    }
}
fn main() {}
'''

NESTED_UNIT_PATTERN = NESTED.replace(
    "                let h = 0;",
    "                #[allow(non_camel_case_types)] struct h;\n                let h = h;",
)


def default_sites(text):
    result = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        code, marker, names = line.partition(" // ")
        if not marker:
            continue
        level, *identifiers = names.split()
        for identifier in identifiers:
            occurrence = re.search(rf"\b{re.escape(identifier)}\b", code)
            if occurrence is None:
                raise ValueError((line, identifier))
            result[Finding(LINT, "main.rs", number, occurrence.start() + 1,
                           "error" if level == "deny" else "warning")] += 1
    return result


def main():
    changed = SOURCE.replace("let q = p; // warn q", "let quantity = p;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        for text in (SOURCE, changed):
            require("pinned default names", default_sites(text), locations(driver(reference, text, {LINT})))
        for configuration in ("", "min-ident-chars-threshold = 0\n",
                              'min-ident-chars-threshold = 2\nallowed-idents-below-min-chars = ["p"]\n'):
            for workspace in (reference, root):
                (workspace / "clippy.toml").write_text(configuration)
            expected = driver(reference, SOURCE, {LINT})
            if configuration.startswith("min-ident-chars-threshold = 0") and expected:
                raise ValueError("zero threshold must be quiet")
            if configuration.startswith("min-ident-chars-threshold = 2"):
                binding_line = next(i for i, line in enumerate(SOURCE.splitlines(), 1) if "let (p, x" in line)
                if not any(s.line == binding_line and s.column == 13 for s, _ in expected):
                    raise ValueError("replacing the allowlist must expose the written x")
            original = check(root, SOURCE, {LINT}, expected, clippy=True)
            edited = check(root, changed, {LINT}, driver(reference, changed, {LINT}), clippy=True)
            edits(root, (SOURCE, original), (changed, edited), clippy=True)
        for workspace in (reference, root):
            (workspace / "clippy.toml").write_text("")
        nested = driver(reference, NESTED, {LINT})
        if {(s.line, s.column, s.level) for s, _ in nested} != {
            (10, 21, "warning"), (13, 13, "warning"), (16, 13, "warning")
        }:
            raise ValueError(nested)
        check(root, NESTED, {LINT}, nested, clippy=True)
        unit_pattern = driver(reference, NESTED_UNIT_PATTERN, {LINT})
        if {(s.line, s.column, s.level) for s, _ in unit_pattern} != {
            (10, 55, "warning"), (14, 13, "warning"), (17, 13, "warning")
        }:
            raise ValueError(unit_pattern)
        check(root, NESTED_UNIT_PATTERN, {LINT}, unit_pattern, clippy=True)
    print("Pinned identifier length, configuration and served reversal matched.")


if __name__ == "__main__":
    main()
