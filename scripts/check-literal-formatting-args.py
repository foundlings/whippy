"""Compare written literal formatting arguments with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from clippy_tree import CACHE
from edit_observations import compare_served
from project_edits import scan_groups
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::literal_string_with_formatting_args"
NAMES = {LINT}
PINNED = CACHE / "ui/literal_string_with_formatting_arg.rs"
AUTHORED = r'''#![allow(dead_code, unused_variables)]
#![warn(clippy::literal_string_with_formatting_args)]
fn cases(item: Option<usize>) {
    let local = 1;
    item.expect("{local} {local:?}");
    item.expect("{0:?} {:06x}");
    item.expect("{absent:?}");
    item.expect("{0}");
    item.expect("{{local}}");
    format!("{local}");
    let label = 2;
    item.expect("{label:>10}");
}
fn unicode(item: Option<usize>) {
    let ш = 1;
    item.expect("{ш}");
}
fn main() {}
'''
EDITED = AUTHORED.replace('"{local} {local:?}"', '"{missing} {{missing}}"', 1)


def reference(folder, source, *, expected_count, paired_lines=None):
    companions = Counter()
    exact = Counter()
    edits = Counter()
    expected = driver(
        folder,
        source,
        NAMES,
        paired_primary=(LINT, companions),
        companion_count={0, 1},
        ordered_ranges=exact,
        suggestions=edits,
    )
    require("pinned diagnostic count", expected_count, locations(expected).total())
    if paired_lines is not None:
        require("pinned companion lines", Counter(paired_lines), Counter(line for line, _ in companions.elements()))
    require("primary span anchors", locations(expected), Counter(site for site, _ in exact.elements()))
    require("pinned no-edit behavior", Counter(), edits)
    return expected, exact


def compare(root, source, oracle, clippy):
    expected, exact = oracle
    report = check(root, source, NAMES, expected, messages=True, clippy=clippy)
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]),
         tuple((s["path"], s["line"], s["column"], s["end_line"], s["end_column"])
               for s in row["primary_spans"]))
        for row in report["diagnostics"] if row["code"] == LINT
    )
    require("format placeholder primary spans and levels", exact, actual)
    require("no suggested edits", Counter(), Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda name: name)
    ))
    return source, report


def main():
    with TemporaryDirectory(dir="scratch") as folder_name:
        folder = Path(folder_name).resolve()
        root = package(folder)
        pinned_source = PINNED.read_text()
        pinned = reference(folder, pinned_source, expected_count=13, paired_lines=(36, 38, 40))
        authored = reference(folder, AUTHORED, expected_count=3, paired_lines=(5, 6))
        edited = reference(folder, EDITED, expected_count=2, paired_lines=(6,))
        for clippy in (False, True):
            compare(root, pinned_source, pinned, clippy)
            authored_report = compare(root, AUTHORED, authored, clippy)
            edited_report = compare(root, EDITED, edited, clippy)
            compare_served(
                BINARY,
                root,
                folder / f"served-{clippy}",
                root / "main.rs",
                [authored_report, edited_report, authored_report],
                clippy=clippy,
            )


if __name__ == "__main__":
    main()
