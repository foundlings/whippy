"""Compare written string and character diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = Path("corpus/strings/main.rs")
SITES = {
    "octal_escapes": [(5, 24), (5, 28), (6, 25), (46, 14), (53, 27)],
    "invisible_characters": [(9, 21), (51, 17)],
    "non_ascii_literal": [(9, 21), (11, 19), (27, 26), (51, 17), (54, 36)],
    "needless_raw_string_hashes": [(15, 18)],
    "needless_raw_strings": [(13, 21), (14, 17), (52, 19), (54, 36)],
    "byte_char_slices": [(17, 17), (18, 23)],
    "char_lit_as_u8": [(22, 21), (27, 26), (47, 13), (61, 13), (62, 13)],
}
NAMES = {f"clippy::{name}" for name in SITES}
EXPECTED = Counter(
    Finding(f"clippy::{name}", SOURCE.name, line, column,
            "error" if name == "invisible_characters" or line in (46, 47) else "warning")
    for name, sites in SITES.items() for line, column in sites
)

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = SOURCE.read_text()
    changed = original.replace(r'"x\071\06!"', '"replacement"').replace(
        "&[b'O', b'K']", 'b"OK"', 1)
    if original == changed:
        raise ValueError("controls did not change")
    reports = []
    for text, expected in (
        (original, EXPECTED),
        (changed, Counter({site: count for site, count in EXPECTED.items()
                           if site.line not in (5, 17)})),
    ):
        observed = driver(folder, text, NAMES)
        require("Clippy locations and levels", expected, locations(observed))
        reports.append((text, observed))
    clean = []
    for text, observed in reports:
        report = check(root, text, NAMES, observed, messages=True)
        clean.append((text, report))
        check(root, text, NAMES, observed, messages=True, clippy=True)
    original_report, changed_report = clean
    edits(root, original_report, changed_report)
    print("matched seven literal lints, including 24 original and 21 edited sites")
