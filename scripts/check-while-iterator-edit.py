"""Compare original exact iterator-loop header edits and exercise served reversal."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::while_let_on_iterator"
SOURCE = '''#![allow(unused)]
#![warn(clippy::while_let_on_iterator)]
struct Cursor(u8);
impl Iterator for Cursor {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.0 == 0 { return None; }
        self.0 -= 1;
        Some(self.0)
    }
}
impl Cursor {
    fn exhaust(&mut self) {
        while let Some(_) = self.next() {}
        let _remaining = self.0;
    }
}
fn main() {
    let mut iter = [1_u8, 2].into_iter();
    while let Some(value) = iter.next() { let _ = value; }
    let mut retained = [3_u8, 4].into_iter();
    while let Some(value) = retained.next() { let _ = value; }
    let _remaining = retained.len();
    let mut used_in_body = [5_u8, 6].into_iter();
    while let Some(value) = used_in_body.next() {
        let _ = (value, used_in_body.len());
    }
}

fn label() {
    let mut iter = [7_u8, 8].into_iter();
    'while_items: while let Some(item) = iter.next() {
        if item == 8 { break 'while_items; }
    }
}
'''
EXPECTED = Counter({
    (("main.rs", (14, 9), (14, 40), "for _ in self.by_ref()", "MachineApplicable"),): 1,
    (("main.rs", (20, 5), (20, 40), "for value in iter", "MachineApplicable"),): 1,
    (("main.rs", (22, 5), (22, 44), "for value in retained.by_ref()", "MachineApplicable"),): 1,
    (("main.rs", (32, 5), (32, 53), "'while_items: for item in iter", "MachineApplicable"),): 1,
})


def reference(folder, source, expected):
    suggestions = Counter()
    oracle = driver(folder, source, {LINT}, suggestions=suggestions)
    groups = Counter()
    for (_, group), count in suggestions.items():
        groups[group] += count
    require("pinned while-let edits", expected, groups)
    return oracle


def scanned(root, source, oracle, expected, clippy):
    report = check(root, source, {LINT}, oracle, clippy=clippy)
    actual = Counter(group for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("Whippy while-let edits", expected, actual)
    return report


def applied(source):
    lines = source.splitlines(keepends=True)
    groups = sorted((edit for group in EXPECTED for edit in group), reverse=True)
    for _, (line, start), (end_line, end), text, _ in groups:
        assert line == end_line
        old = lines[line - 1]
        assert old[start - 1:end - 1].count("while let Some") == 1
        lines[line - 1] = old[:start - 1] + text + old[end - 1:]
    return "".join(lines)


def main():
    with TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = applied(SOURCE)
        after = reference(folder, changed, Counter())
        require("applying the edits clears Clippy warnings", Counter(), locations(after))
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            expected = EXPECTED if level != "allow" else Counter()
            oracle = reference(folder, source, expected)
            for clippy in (False, True):
                initial = scanned(root, source, oracle, expected, clippy)
                if level == "warn":
                    clean = scanned(root, changed, after, Counter(), clippy)
                    edits(root, (SOURCE, initial), (changed, clean), clippy=clippy)


if __name__ == "__main__":
    main()
