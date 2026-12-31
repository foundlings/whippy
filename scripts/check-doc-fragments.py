"""Compare raw and escaped doc-fragment footnotes with the Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::doc_suspicious_footnotes"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/doc_suspicious_footnotes_fragments.rs")
SOURCE = SOURCE_PATH.read_text()
REPAIRED = SOURCE.replace(
    'Raw missing [^1]."#] // target',
    'Raw resolved [^2]."#]',
    1,
)
if REPAIRED == SOURCE:
    raise ValueError("repair did not resolve one marked footnote")


def marked(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// target" not in line:
            continue
        before_marker = line.partition("// target")[0]
        equals = before_marker.find("=")
        if equals < 0:
            raise ValueError(("missing doc literal", number, line))
        start = equals + 1
        while start < len(before_marker) and before_marker[start].isspace():
            start += 1
        findings[Finding(LINT, "main.rs", number, start + 1, level)] += 1
    return findings


def main():
    unsupported = '''#![warn(clippy::doc_suspicious_footnotes)]
#[doc = "Unsupported escape\\t[^99]."]
fn unsupported() {}
fn main() {}
'''
    for level, severity in (("warn", "warning"), ("deny", "error")):
        source = SOURCE.replace(f"#![warn({LINT})]", f"#![{level}({LINT})]", 1)
        repaired = REPAIRED.replace(f"#![warn({LINT})]", f"#![{level}({LINT})]", 1)
        unsupported_source = unsupported.replace(
            f"#![warn({LINT})]", f"#![{level}({LINT})]", 1,
        )
        wanted = marked(source, severity)
        repaired_wanted = marked(repaired, severity)
        require(f"{level} original markers", 3, sum(wanted.values()))
        require(f"{level} repaired markers", 2, sum(repaired_wanted.values()))
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            original_driver = driver(driver_folder, source, NAMES)
            require(f"{level} Clippy-driver sites", wanted, locations(original_driver))
            repaired_driver = driver(driver_folder, repaired, NAMES)
            require(f"{level} repaired Clippy-driver sites", repaired_wanted,
                    locations(repaired_driver))
            unsupported_report = check(root, unsupported_source, NAMES, Counter())
            for profile in ("native", "clippy"):
                clippy = profile == "clippy"
                original = check(root, source, NAMES, original_driver, clippy=clippy)
                changed = check(root, repaired, NAMES, repaired_driver, clippy=clippy)
                check(root, unsupported_source, NAMES, Counter(), clippy=clippy)
                edits(root, (source, original), (repaired, changed), (source, original),
                      clippy=clippy)
            if unsupported_report["outcome"] == "findings":
                raise ValueError("unsupported cooked escape produced a footnote finding")
    print("doc footnotes matched raw and source-mapped escaped fragments")


main()
