"""Compare immutable string initializer chains with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::const_is_empty"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = Path("corpus/typed/const_is_empty_local_chains.rs").read_text()
REPAIRED = SOURCE.replace(
    "let _ = empty_alias.is_empty(); // target",
    "let _ = empty_alias.len() == 0;",
    1,
)
if REPAIRED == SOURCE:
    raise ValueError("repair did not change a marked empty check")


def marked(source, severity):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// target" not in line:
            continue
        code = line.partition("// target")[0]
        start = code.rfind("= ") + 2
        if start < 2:
            raise ValueError((number, line))
        findings[Finding(LINT, "main.rs", number, start + 1, severity)] += 1
    return findings


def main():
    for level, severity in (("warn", "warning"), ("deny", "error")):
        source = SOURCE.replace(f"#![warn({LINT})]", f"#![{level}({LINT})]", 1)
        repaired = REPAIRED.replace(f"#![warn({LINT})]", f"#![{level}({LINT})]", 1)
        expected = marked(source, severity)
        repaired_expected = marked(repaired, severity)
        require(f"{level} original marker count", 7, sum(expected.values()))
        require(f"{level} repaired marker count", 6, sum(repaired_expected.values()))
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            original_driver = driver(driver_folder, source, NAMES)
            require(f"{level} driver sites", expected, locations(original_driver))
            repaired_driver = driver(driver_folder, repaired, NAMES)
            require(f"{level} repaired driver sites", repaired_expected,
                    locations(repaired_driver))
            for clippy in (False, True):
                original = check(root, source, NAMES, original_driver, clippy=clippy)
                changed = check(root, repaired, NAMES, repaired_driver, clippy=clippy)
                edits(root, (source, original), (repaired, changed), (source, original),
                      clippy=clippy)
    print("immutable local string emptiness controls matched")


main()
