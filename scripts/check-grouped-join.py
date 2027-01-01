"""Keep the pinned diagnostic span but restore the delimiters consumed by its edit."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, package

LINT = "clippy::unnecessary_join"


def require(label, expected, observed):
    if expected != observed:
        raise ValueError((label, expected, observed))


def grouped(folder, root, depth):
    opening, closing = "(" * depth, ")" * depth
    prefix = '    let _ = ' + opening + '["a".to_owned()].into_iter().'
    line = prefix + 'collect::<Vec<_>>()' + closing + '.join("");'
    source = f"#![warn({LINT})]\nfn main() {{\n{line}\n}}\n"
    ranges = Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=ranges)
    require("one pinned warning", 1, expected.total())
    report = check(root, source, {LINT}, expected, clippy=True, messages=True)
    row, = [row for row in report["diagnostics"] if row["code"] == LINT]
    span, = row["primary_spans"]
    site = Finding(LINT, row["path"], row["line"], row["column"], row["severity"])
    require("pinned range", ranges, Counter({(site, span["end_line"], span["end_column"]): 1}))
    group, = scan_groups(row, lambda path: path)
    (path, start, end, replacement, applicability), = group
    require("automatic edit", ("main.rs", (3, len(prefix) + 1), (3, len(line)), "MachineApplicable"),
            (path, start, end, applicability))
    edited = line[:start[1] - 1] + replacement + line[end[1] - 1:]
    require("preserve grouping", prefix + "collect::<String>()" + closing + ";", edited)
    require("fixed input", Counter(), driver(folder, source.replace(line, edited), {LINT}))


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        package_root = package(directory)
        for layers in (1, 2):
            grouped(directory, package_root, layers)
