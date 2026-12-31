"""Compare written String and str byte-length patterns with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::needless_as_bytes"
NAMES = {LINT}
SOURCE_PATH = Path("corpus/typed/needless_as_bytes.rs")


def reference(directory, text, severity, count):
    expected = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        code, marker, name = line.partition("// hit:")
        if marker:
            expected[Finding(LINT, "main.rs", number, code.index(name) + 1, severity)] += 1
    require("marked count", count, expected.total())
    pinned = driver(directory, text, NAMES)
    require("driver locations", expected, locations(pinned))
    return pinned


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for level, severity in (("warn", "warning"), ("deny", "error")):
            source = SOURCE_PATH.read_text().replace("#![warn(", f"#![{level}(")
            edited = source.replace('label.as_bytes().len()); // hit:label', 'label.len());')
            before = reference(directory, source, severity, 8)
            after = reference(directory, edited, severity, 7)
            for clippy in (False, True):
                clean = check(root, source, NAMES, before, clippy=clippy)
                changed = check(root, edited, NAMES, after, clippy=clippy)
                edits(root, (source, clean), (edited, changed), (source, clean), clippy=clippy)
    print("Byte length controls and served reversals matched")


if __name__ == "__main__":
    main()
