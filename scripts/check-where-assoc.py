"""Compare associated type where-clause locations with rustc and Whippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "deprecated_where_clause_location"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE_PATH = Path("corpus/typed/deprecated_where_clause_location.rs")
SOURCE = SOURCE_PATH.read_text()
REPAIRED = SOURCE.replace(
    "type Single<'a> /* target */ where Self: 'a = &'a ();",
    "type Single<'a> = &'a () where Self: 'a;",
    1,
)
if REPAIRED == SOURCE:
    raise ValueError("repair did not change a marked where clause")


def marked(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        marker = "/* target */"
        if marker in line:
            start = line.index(marker) + len(marker)
            column = line.index("where", start) + 1
            findings[Finding(LINT, "main.rs", number, column, level)] += 1
    return findings


def rustc_driver(folder, source, edition):
    path = folder / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        ["rustc", f"--edition={edition}", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, path],
        capture_output=True, text=True, timeout=180,
    )
    findings = Counter()
    for line in process.stderr.splitlines():
        item = json.loads(line)
        code = item.get("code")
        lint = code.get("code") if code else None
        if lint in NAMES and item["level"] in {"warning", "error"}:
            primary = next(span for span in item["spans"] if span["is_primary"])
            finding = Finding(lint, Path(primary["file_name"]).name,
                              primary["line_start"], primary["column_start"], item["level"])
            findings[finding] += 1
        elif item["level"] == "error" and not item["message"].startswith("aborting due to "):
            raise ValueError(item["message"])
    if process.returncode != int(any(site.level == "error" for site in findings)):
        raise ValueError(("rustc driver status", edition, process.returncode, findings))
    return findings


def compare_drivers(rustc_folder, clippy_folder, source, expected, edition, label):
    rustc = rustc_driver(rustc_folder, source, edition)
    require(f"{label} rustc sites", expected, rustc)
    clippy_driver = driver(clippy_folder, source, NAMES, edition=edition)
    require(f"{label} Clippy-driver sites", expected, locations(clippy_driver))
    return clippy_driver


def main():
    for edition in (2021, 2024):
        for level, severity in (("warn", "warning"), ("deny", "error")):
            source = SOURCE.replace(
                "#![warn(deprecated_where_clause_location)]",
                f"#![{level}(deprecated_where_clause_location)]", 1,
            )
            repaired = REPAIRED.replace(
                "#![warn(deprecated_where_clause_location)]",
                f"#![{level}(deprecated_where_clause_location)]", 1,
            )
            wanted = marked(source, severity)
            repaired_wanted = marked(repaired, severity)
            require(f"{edition} {level} marked sites", 2, sum(wanted.values()))
            require(f"{edition} {level} repaired sites", 1, sum(repaired_wanted.values()))
            with tempfile.TemporaryDirectory(dir="scratch") as temporary:
                folder = Path(temporary).resolve()
                rustc_folder = folder / "rustc"
                rustc_folder.mkdir()
                driver_folder = folder / "driver"
                driver_folder.mkdir()
                root = package(folder, edition=edition)
                before = compare_drivers(rustc_folder, driver_folder, source, wanted, edition,
                                         f"{edition} {level} original")
                after = compare_drivers(
                    rustc_folder, driver_folder, repaired, repaired_wanted, edition,
                    f"{edition} {level} repair",
                )
                for profile in ("native", "clippy"):
                    clippy = profile == "clippy"
                    original = check(root, source, NAMES, before, clippy=clippy)
                    changed = check(root, repaired, NAMES, after, clippy=clippy)
                    edits(root, (source, original), (repaired, changed), (source, original),
                          clippy=clippy)
    print("associated type where-clause locations matched rustc in editions 2021 and 2024")


main()
