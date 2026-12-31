"""Compare written double negations with pinned rustc and Whippy."""
from collections import Counter
import tempfile
from pathlib import Path

from live import reference_levels
from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "double_negations"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/double_negations.rs")
SOURCE = SOURCE_PATH.read_text()
REPAIRED = SOURCE.replace("let _ = /* target */ --value;", "let _ = -value;", 1)
if REPAIRED == SOURCE:
    raise ValueError("repair did not alter a marked pair")


def marked(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        marker = "/* target */"
        if marker in line:
            start = line.index(marker) + len(marker)
            column = line.index("-", start) + 1
            findings[Finding(LINT, "main.rs", number, column, level)] += 1
    return findings


def pinned(source):
    with tempfile.TemporaryDirectory(dir="corpus") as temporary:
        path = Path(temporary) / "main.rs"
        path.write_text(source)
        return Counter(
            Finding(site.lint, site.path, site.line, site.column, level)
            for site, level in reference_levels(path, compiler_only=True)
            if site.lint in NAMES
        )


def compare_drivers(directory, source, expected, label):
    rustc = pinned(source)
    require(f"{label} pinned rustc sites", expected, rustc)
    clippy_driver = driver(directory, source, NAMES)
    require(f"{label} Clippy-driver sites", expected, locations(clippy_driver))
    return clippy_driver


def main():
    for level, severity in (("warn", "warning"), ("deny", "error")):
        source = SOURCE.replace("#![warn(double_negations)]", f"#![{level}(double_negations)]", 1)
        repaired = REPAIRED.replace("#![warn(double_negations)]", f"#![{level}(double_negations)]", 1)
        wanted = marked(source, severity)
        repaired_wanted = marked(repaired, severity)
        require(f"{level} marked site count", 7, sum(wanted.values()))
        require(f"{level} repaired site count", 6, sum(repaired_wanted.values()))
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = package(folder)
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            original_driver = compare_drivers(driver_folder, source, wanted, f"{level} original")
            changed_driver = compare_drivers(driver_folder, repaired, repaired_wanted,
                                             f"{level} repair")
            for profile in ("native", "clippy"):
                clippy = profile == "clippy"
                original = check(root, source, NAMES, original_driver, clippy=clippy)
                changed = check(root, repaired, NAMES, changed_driver, clippy=clippy)
                edits(root, (source, original), (repaired, changed), (source, original),
                      clippy=clippy)
    print("double_negations matched pinned rustc across warning, denial and edit reversal")


main()
