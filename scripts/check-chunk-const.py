"""Compare original chunk-size controls against the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::chunks_exact_to_as_chunks"
SOURCE = Path("corpus/typed/chunks_exact_to_as_chunks_const.rs").read_text()


def reference(folder, text, severity):
    pinned = driver(folder, text, {LINT})
    wanted = Counter(Finding(LINT, "main.rs", number, line.index(".chunks_exact") + 2, severity)
                     for number, line in enumerate(text.splitlines(), 1) if "// hit" in line)
    require("pinned chunk starts and levels", wanted, locations(pinned))
    return pinned


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for level, severity in (("warn", "warning"), ("deny", "error")):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            repaired = source.replace("size_of::<u32>()); // hit", "runtime);")
            require("original sites", 6, source.count("// hit"))
            require("edited sites", 5, repaired.count("// hit"))
            before = reference(directory, source, severity)
            after = reference(directory, repaired, severity)
            for clippy in (False, True):
                original = check(root, source, {LINT}, before, clippy=clippy)
                changed = check(root, repaired, {LINT}, after, clippy=clippy)
                edits(root, (source, original), (repaired, changed), (source, original),
                      clippy=clippy)
    print("Chunk-size controls and served reversals matched")


if __name__ == "__main__":
    main()
