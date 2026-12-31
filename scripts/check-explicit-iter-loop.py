"""Compare direct standard explicit iteration with the pinned Clippy driver."""
import tempfile
from pathlib import Path

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::explicit_iter_loop"
names = {lint, "unfulfilled_lint_expectations"}
source = '''#![warn(clippy::explicit_iter_loop)]
use std::slice;
use std::collections::LinkedList;
fn run(mut values: Vec<u8>, shared: &Vec<u8>, mutable: &mut Vec<u8>, array: [u8; 33]) {
    for _ in values.iter() {}
    for _ in values.iter_mut() {}
    for _ in shared.iter() {}
    for _ in mutable.iter() {}
    for _ in &values {}
    values.iter();
    for _ in array.iter() {}
    #[clippy::msrv = "1.52"]
    fn old(array: [u8; 33]) { for _ in array.iter() {} }
    #[allow(clippy::explicit_iter_loop)]
    fn allowed(values: Vec<u8>) { for _ in values.iter() {} }
    struct Custom(Vec<u8>);
    impl Custom { fn iter(&self) -> slice::Iter<'_, u8> { self.0.iter() } }
    let custom = Custom(Vec::new());
    for _ in custom.iter() {}
    let list = LinkedList::<u8>::new();
    for _ in list.iter() {}
}
'''



with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    accepted = (
        "    for _ in values.iter() {}",
        "    for _ in values.iter_mut() {}",
        "    for _ in shared.iter() {}",
        "    for _ in array.iter() {}",
        "    for _ in list.iter() {}",
    )
    lines = source.splitlines()
    expected_starts = set()
    for line in accepted:
        marker = next(
            marker for marker in (
                "values.iter_mut()", "values.iter()", "shared.iter()",
                "array.iter()", "list.iter()",
            ) if marker in line
        )
        expected_starts.add((lines.index(line) + 1, line.index(marker) + 1))
    for level in ("warn", "deny"):
        text = source.replace("#![warn(", f"#![{level}(", 1)
        expected = driver(folder, text, names)
        require("pinned direct iteration starts", expected_starts,
                {(site.line, site.column) for site in locations(expected) if site.lint == lint})
        for clippy in (False, True):
            report = check(root, text, names, expected, clippy=clippy)
            actual = [d for d in report["diagnostics"] if d["code"] == lint]
            if len(actual) != len(expected_starts):
                raise ValueError(("diagnostic count", len(expected_starts), actual))

    changed = source.replace("values.iter()", "&values", 1)
    for clippy in (False, True):
        states = []
        for text in (source, changed, source):
            expected = driver(folder, text, names)
            states.append((text, check(root, text, names, expected, clippy=clippy)))
        edits(root, *states, clippy=clippy)

print("Explicit iteration starts, levels and served reversals matched.")
