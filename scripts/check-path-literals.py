"""Check Path::join literal fixes, including escaped source spelling."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require, Finding

LINT = "clippy::needless_borrows_for_generic_args"
SOURCE = Path("corpus/typed/needless_borrows_for_generic_args_path_join.rs")


def compare(folder, root, text, count):
    spans, fixes = Counter(), Counter()
    expected = driver(folder, text, {LINT}, primary_ranges=spans, suggestions=fixes)
    require("number of warnings", count, expected.total())
    require("number of fixes", count, fixes.total())
    for (_, group) in fixes:
        require("one machine edit", ["MachineApplicable"], [edit[-1] for edit in group])
    report = check(root, text, {LINT}, expected, messages=True, clippy=True)
    require("full argument", spans, primary_ranges(report, {LINT}))
    observed = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("escaped literal edits", fixes, observed)
    return report


def main():
    source = SOURCE.read_text()
    fixed = source.replace('join(&"child")', 'join("child")', 1).replace('join(&&"', 'join("')
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        original = compare(folder, root, source, 2)
        clean = compare(folder, root, fixed, 0)
        edits(root, (source, original), (fixed, clean), clippy=True)
    print("Single and repeated literal borrows matched, including served reversals.")


if __name__ == "__main__":
    main()
