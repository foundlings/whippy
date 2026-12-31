"""Compare chunk-size const-evaluability controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::chunks_exact_to_as_chunks"
NAMES = {LINT}
FIXTURES = (
    Path("corpus/typed/chunks_exact_to_as_chunks.rs"),
    Path("corpus/typed/chunks_exact_to_as_chunks_const.rs"),
)


def main():
    with TemporaryDirectory(prefix="whippy-chunk-const-") as folder:
        directory = Path(folder)
        root = package(directory)
        controls = [(path, path.read_text()) for path in FIXTURES]
        reports = []
        expected_counts = (6, 5)
        for (path, source), expected_count in zip(controls, expected_counts, strict=True):
            expected = driver(directory, source, NAMES)
            require(f"pinned finding count for {path.name}", Counter({LINT: expected_count}),
                    Counter({LINT: locations(expected).total()}))
            reports.append((path, source, expected))

        for clippy in (False, True):
            for path, source, expected in reports:
                check(root, source, NAMES, expected, clippy=clippy)
            source = reports[1][1]
            denied = source.replace("#![warn(", "#![deny(", 1)
            denied_expected = driver(directory, denied, NAMES)
            check(root, denied, NAMES, denied_expected, clippy=clippy)

        path, source, expected = reports[1]
        repaired = source.replace("slice.chunks_exact(size_of::<u32>())", "slice.chunks(2)", 1)
        repaired_expected = driver(directory, repaired, NAMES)
        for clippy in (False, True):
            checked = [
                (source, check(root, source, NAMES, expected, clippy=clippy)),
                (repaired, check(root, repaired, NAMES, repaired_expected, clippy=clippy)),
                (source, check(root, source, NAMES, expected, clippy=clippy)),
            ]
            edits(root, *checked, clippy=clippy)
        print("Chunk-size const-evaluability driver controls and edit reversals matched")


if __name__ == "__main__":
    main()
