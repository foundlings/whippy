"""Compare written empty enum controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package, primary_ranges

LINT = "clippy::empty_enums"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::empty_enums)]
enum Top {}
enum Nonempty { Present }
#[cfg(any())]
enum Disabled {}
enum ConditionalVariant { #[cfg(any())] Gone }
mod nested {
    enum Inner {}
    enum NestedNonempty { Present }
}
fn main() {}
"""
REPAIRED = SOURCE.replace("enum Top {}", "enum Top { Added }")


def expected(source, level):
    severity = {"warn": "warning", "deny": "error", "allow": ""}[level]
    found = Counter()
    if severity:
        for number, line in enumerate(source.splitlines(), 1):
            if line.lstrip().startswith("enum Top {") or line.lstrip().startswith("enum Inner {"):
                found[Finding(LINT, "main.rs", number, line.index("enum") + 1, severity)] += 1
    return found


def leveled(source, level):
    return source.replace("#![warn(clippy::empty_enums)]", f"#![{level}(clippy::empty_enums)]", 1)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = leveled(SOURCE, level)
            ranges = Counter()
            oracle = driver(folder, source, NAMES, primary_ranges=ranges)
            require(f"{level} pinned empty enum starts and levels", expected(source, level), locations(oracle))
            for clippy in (False, True):
                report = check(root, source, NAMES, oracle, clippy=clippy)
                require(f"{level} Whippy empty enum ranges", ranges, primary_ranges(report, NAMES))

        initial_source = leveled(SOURCE, "warn")
        changed_source = leveled(REPAIRED, "warn")
        initial_driver = driver(folder, initial_source, NAMES)
        changed_driver = driver(folder, changed_source, NAMES)
        for clippy in (False, True):
            initial = check(root, initial_source, NAMES, initial_driver, clippy=clippy)
            changed = check(root, changed_source, NAMES, changed_driver, clippy=clippy)
            edits(root, (initial_source, initial), (changed_source, changed), (initial_source, initial), clippy=clippy)
    print("Written empty enum controls and served reversal matched")


if __name__ == "__main__":
    main()
