"""Compare original resolved println controls with Clippy and both Whippy profiles."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_trailing_comma"
SOURCE = Path("corpus/typed/unnecessary_trailing_comma.rs").read_text()


def expected(source):
    sites = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        marker = next(
            (marker for marker in ("// lint-warning", "// lint-error") if marker in line),
            None,
        )
        if marker is None:
            continue
        comma = line.rfind(",", 0, line.index(marker))
        if comma < 0:
            raise ValueError(("missing marked comma", line_number))
        start = comma
        while start > 0 and line[start - 1].isspace() and line[start - 1] != "\n":
            start -= 1
        level = "error" if marker == "// lint-error" else "warning"
        sites[Finding(LINT, "main.rs", line_number, start + 1, level)] += 1
    return sites


def main():
    repaired = SOURCE.replace(
        'println!("plain",); // lint-warning',
        'println!("plain");',
        1,
    )
    original_expected = expected(SOURCE)
    repaired_expected = expected(repaired)
    require("explicit original marker count", 6, sum(original_expected.values()))
    require("explicit one-site repair count", 5, sum(repaired_expected.values()))
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        original_driver = driver(folder, SOURCE, {LINT})
        repaired_driver = driver(folder, repaired, {LINT})
        require("original Clippy starts and levels", original_expected, locations(original_driver))
        require("repaired Clippy starts and levels", repaired_expected, locations(repaired_driver))
        for clippy in (False, True):
            original = check(root, SOURCE, {LINT}, original_driver, clippy=clippy)
            fixed = check(root, repaired, {LINT}, repaired_driver, clippy=clippy)
            restored = check(root, SOURCE, {LINT}, original_driver, clippy=clippy)
            edits(
                root,
                (SOURCE, original),
                (repaired, fixed),
                (SOURCE, restored),
                clippy=clippy,
            )
    print("Original println trailing-comma controls and served reversal matched.")


if __name__ == "__main__":
    main()
