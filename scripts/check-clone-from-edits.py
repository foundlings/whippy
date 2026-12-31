"""Compare the complete Copy clone_from deletion with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::non_canonical_clone_impl"
NAMES = {LINT}
SOURCE = '''#![allow(unused)]
#![warn(clippy::non_canonical_clone_impl)]
#[derive(Copy)]
struct Byte(u8);

impl Clone for Byte {
    fn clone(&self) -> Self { *self }

    fn clone_from(&mut self, input: &Self) {
        self.0 = input.0;
    }
}

struct Owned(String);
impl Clone for Owned {
    fn clone(&self) -> Self { Self(self.0.clone()) }
    fn clone_from(&mut self, input: &Self) { self.0.clone_from(&input.0); }
}

#[derive(Clone, Copy)]
struct Derived(u8);

fn main() {}
'''

EXPECTED = Counter({
    (("main.rs", (9, 5), (11, 6), "", "MaybeIncorrect"),): 1,
})


def pinned(folder, source, expected):
    suggestions = Counter()
    diagnostics = driver(folder, source, NAMES, suggestions=suggestions)
    groups = Counter()
    for (_, group), count in suggestions.items():
        groups[group] += count
    require("Clippy clone_from deletion", expected, groups)
    return diagnostics


def scanned(root, source, expected, oracle, clippy):
    report = check(root, source, NAMES, oracle, clippy=clippy)
    groups = Counter(group for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("Whippy clone_from deletion", expected, groups)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            expected = Counter() if level == "allow" else EXPECTED
            oracle = pinned(folder, source, expected)
            for clippy in (False, True):
                scanned(root, source, expected, oracle, clippy)

        changed = SOURCE.replace(
            "    fn clone_from(&mut self, input: &Self) {\n"
            "        self.0 = input.0;\n"
            "    }\n", "")
        require("method deletion changes source", True, changed != SOURCE)
        before = pinned(folder, SOURCE, EXPECTED)
        after = pinned(folder, changed, Counter())
        require("deleted method clears Clippy lint", Counter(), locations(after))
        for clippy in (False, True):
            original = scanned(root, SOURCE, EXPECTED, before, clippy)
            edited = scanned(root, changed, Counter(), after, clippy)
            edits(root, (SOURCE, original), (changed, edited), clippy=clippy)


if __name__ == "__main__":
    main()
