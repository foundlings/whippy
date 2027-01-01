"""Compare written standard string extension checks with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require
from nagz_differential import Finding

LINT = "clippy::case_sensitive_file_extension_comparisons"
NAMES = {LINT}
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::case_sensitive_file_extension_comparisons)]
use std::string::String;
struct Custom;
impl Custom { fn ends_with(self, _: &str) {} }
fn is_rust_file(filename: &str) -> bool {
    filename.ends_with(".rs") // hit
}
fn main() {
    let _ = String::new().ends_with(".ext12"); // hit
    let _ = "str".ends_with(".ext12"); // hit
    {
        let _ = "str".ends_with(".ext12"); // hit
    }
    Custom.ends_with(".ext12");
    let _ = String::new().ends_with(".EXT12"); // hit
    let _ = "str".ends_with(".EXT12"); // hit
    let _ = String::new().to_lowercase().ends_with(".EXT12");
    let _ = String::new().to_uppercase().ends_with(".EXT12");
    let _ = String::new().ends_with(".eXT12");
    let _ = "str".ends_with(".eXT12");
    let _ = String::new().ends_with(".EXT123");
    let _ = "str".ends_with(".EXT123");
    let _ = String::new().ends_with("a.ext");
    let _ = "str".ends_with("a.extA");
    let _ = String::new().ends_with(".123");
    let _ = "str".ends_with(".123");
}
#[clippy::msrv = "1.69"]
fn old_msrv() { let _ = String::new().ends_with(".ext12"); // hit
}
'''


def expected(source, level):
    result = Counter()
    severity = "error" if level == "deny" else "warning"
    for number, line in enumerate(source.splitlines(), 1):
        if "// hit" not in line or level == "allow":
            continue
        receiver = min((position for token in ("filename", "String::", '"str"')
                        if (position := line.find(token)) >= 0), default=-1)
        if receiver < 0:
            raise ValueError(("missing marked receiver", number, line))
        end = line.rindex(")") + 2
        result[Finding(LINT, "main.rs", number, receiver + 1, severity), number, end] += 1
    return result


def reference(folder, source, level):
    ranges = Counter()
    suggestions = Counter()
    result = driver(folder, source, NAMES, primary_ranges=ranges, suggestions=suggestions)
    required = expected(source, level)
    required_ranges = Counter({(site, line, end): count
                               for (site, line, end), count in required.items()})
    require("pinned written extension sites", required_ranges, ranges)
    require("pinned extension suggestions", sum(required.values()), sum(suggestions.values()))
    for _, group in suggestions:
        if len(group) != 1 or group[0][-1] != "MaybeIncorrect":
            raise ValueError(("pinned extension edit", group))
    return result, ranges, suggestions


def scanned(root, source, oracle, clippy):
    result, ranges, suggestions = oracle
    report = check(root, source, NAMES, result, messages=True, clippy=clippy)
    require("whole extension primary ranges", ranges, primary_ranges(report, NAMES))
    actual = Counter((row["code"], group) for row in report["diagnostics"]
                     if row["code"] == LINT for group in scan_groups(row, lambda path: path))
    expected_groups = Counter((LINT, group) for (_, group) in suggestions)
    require("pinned extension edit groups", expected_groups, actual)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(", 1)
            oracle = reference(folder, source, level)
            for clippy in (False, True):
                original = scanned(root, source, oracle, clippy)
                if level == "warn":
                    updated = source.replace(
                        'filename.ends_with(".rs") // hit',
                        'filename.eq_ignore_ascii_case(".rs")',
                        1,
                    )
                    clean = scanned(root, updated, reference(folder, updated, level), clippy)
                    edits(root, (source, original), (updated, clean), clippy=clippy)
    print("Written case-sensitive extension comparisons matched pinned Clippy.")


if __name__ == "__main__":
    main()
